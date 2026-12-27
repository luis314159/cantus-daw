//! The instruments' scenes as projected vectors (round 40 phase 3, ADR 0126): every variant
//! built and finite, its instrument inside its picture; the pick answers the piece, the
//! microphone or the lid drawn under a point and nothing in the empty room; at rest a frame
//! paints the cached picture, asks for no repaint, builds nothing and allocates no more
//! than an empty frame; a lid drag rebuilds inside the frame budget's share; the selection
//! reads against what is behind it in every theme.
//! Its own test binary: a counting allocator for the thread under measurement.

use cantus_core::inst::chorda_look::{Body, Finish, Look};
use cantus_core::inst::room_look::{Floor, RoomLook, Rug, Walls};
use cantus_core::inst::tympanum::{KitRef, RoomChoice};
use cantus_core::inst::tympanum_kit::{KitDef, RoomDef};
use cantus_ui::scene::{self, Picked, Room, SceneView, Subject};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note();
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note();
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

fn note() {
    let _ = COUNTING.try_with(|c| {
        if c.get() {
            let _ = ALLOCS.try_with(|a| a.set(a.get() + 1));
        }
    });
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn counted<R>(f: impl FnOnce() -> R) -> (R, u64) {
    ALLOCS.with(|a| a.set(0));
    COUNTING.with(|c| c.set(true));
    let r = f();
    COUNTING.with(|c| c.set(false));
    (r, ALLOCS.with(|a| a.get()))
}

const SIZE: egui::Vec2 = egui::vec2(756.0, 452.0);

/// Every test here takes its turn: the two timing tests ran beside the four others, each
/// rendering pictures of its own, and timed them (beta.15's release, the macOS runner's
/// three cores: a lid drag read 2 440 ms at 1.5x, 390 ms on the owner's machine). Cargo
/// runs one test binary at a time, so in turn they time a picture, not a crowd.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn kit_def() -> KitDef {
    KitDef {
        kit: KitRef::default_kit(),
        name: "Studio".into(),
        modelled: true,
        pieces: Vec::new(),
        mics: Vec::new(),
        bleed: Default::default(),
        room: RoomDef {
            width: 600.0,
            depth: 800.0,
            height: 340.0,
            back: 270.0,
        },
        default_room: RoomChoice::Own,
        licence: None,
        credit: None,
        finish: Finish::Maple,
    }
}

/// The reference a picture is timed against (RELEASING L3: a ratio, never a fixed number of
/// milliseconds — beta.20's integration read the kit at 2.30 s against a 2 s budget in WSL's
/// debug build, and under it on the next quiet run): the plainest picture the scene makes, a
/// closed upright on the same stage at the same scale, the best of `tries`, timed in the same
/// test.
fn reference_ms(dark: bool, ppp: f32, tries: usize) -> f64 {
    let v = view(
        piano(Body::Upright, Finish::Black, 0.0, false),
        Room::Stage,
        dark,
    );
    let mut best = f64::MAX;
    for _ in 0..tries {
        let t0 = std::time::Instant::now();
        let img = scene::image(&v, SIZE, ppp);
        best = best.min(t0.elapsed().as_secs_f64() * 1e3);
        assert_eq!(img.size[0], (SIZE.x * ppp).round() as usize);
    }
    best
}

/// How many closed uprights' time the worst open lid may take, and the kit: measured on the
/// owner's machine 2026-12-04 (debug) at x1.80 and x1.49 for the lid, x2.03 to x2.49 for the
/// kit — about twice that, for a runner's other caches.
const LID_RATIO: f64 = 4.0;
const KIT_RATIO: f64 = 5.0;

fn view(subject: Subject, room: Room, dark: bool) -> SceneView {
    SceneView {
        subject,
        room,
        look: RoomLook::default(),
        dark,
        selected: None,
        hovered: None,
        sounding: Vec::new(),
        accent: egui::Color32::from_rgb(92, 175, 233),
        ink: egui::Color32::from_rgb(227, 232, 237),
    }
}

fn piano(body: Body, finish: Finish, lid: f32, mics: bool) -> Subject {
    Subject::Piano {
        look: Look::new(body, finish),
        lid,
        persp: 0.35,
        width: 0.7,
        room_level: 0.35,
        mics,
    }
}

fn kit(mics: bool) -> Subject {
    Subject::Kit {
        kit: KitRef::default_kit(),
        def: Box::new(kit_def()),
        finish: Finish::Maple,
        mics,
        name: None,
    }
}

/// Every piano type × finish × lid × room × mood draws: a picture of the right size, the
/// instrument's outline inside it, every op finite.
#[test]
fn every_variant_draws_finite_and_inside_its_picture() {
    let _turn = turn();
    let mut n = 0;
    for dark in [true, false] {
        for room in Room::ALL {
            for body in Body::ALL {
                for finish in Finish::ALL {
                    for lid in [0.0, 0.55, 1.0] {
                        let v = view(piano(body, finish, lid, true), room, dark);
                        let s = scene::stats(&v, SIZE);
                        assert!(
                            s.finite,
                            "{body:?} {finish:?} {lid} {room:?} {dark}: finite"
                        );
                        assert!(s.ops > 100, "{body:?} {room:?}: drawn ({} ops)", s.ops);
                        let (x0, y0, x1, y1) = s.instrument;
                        assert!(
                            x0 >= 0.0 && y0 >= 0.0 && x1 <= SIZE.x && y1 <= SIZE.y,
                            "{body:?} {finish:?} lid {lid} {room:?}: inside ({x0},{y0})–({x1},{y1})"
                        );
                        n += 1;
                    }
                }
            }
            let s = scene::stats(&view(kit(true), room, dark), SIZE);
            assert!(s.finite && s.ops > 1000, "kit in {room:?}");
            let (x0, y0, x1, y1) = s.instrument;
            assert!(
                x0 >= 0.0 && y0 >= 0.0 && x1 <= SIZE.x && y1 <= SIZE.y,
                "kit in {room:?}"
            );
        }
    }
    assert_eq!(n, 2 * 5 * 4 * 5 * 3);
    // Every floor, walls and rug choice draws too.
    for f in Floor::ALL {
        for w in Walls::ALL {
            let mut v = view(
                piano(Body::Grand, Finish::Black, 1.0, false),
                Room::Studio,
                true,
            );
            v.look = RoomLook {
                room: None,
                floor: Some(*f),
                walls: Some(*w),
                rug: Some(Rug::ALL[(f.key().len() + w.key().len()) % Rug::ALL.len()]),
            };
            assert!(scene::stats(&v, SIZE).finite);
        }
    }
}

/// The piano takes the same share of its picture in a small window and in a large one: its
/// frame is shares of the picture, not points.
#[test]
fn the_piano_is_framed_the_same_at_every_size() {
    let _turn = turn();
    for body in [Body::Concert, Body::Upright] {
        let v = view(piano(body, Finish::Black, 1.0, false), Room::Studio, true);
        let share = |k: f32| {
            let size = egui::vec2(597.0, 397.0) * k;
            let (x0, y0, x1, y1) = scene::stats(&v, size).instrument;
            [x0 / size.x, y0 / size.y, x1 / size.x, y1 / size.y]
        };
        let one = share(1.0);
        for k in [0.75, 1.25, 2.0] {
            for (a, b) in share(k).iter().zip(&one) {
                assert!(
                    (a - b).abs() < 0.003,
                    "{body:?} at {k}: {:?}, {one:?}",
                    share(k)
                );
            }
        }
    }
}

/// The picture of `v` and its camera.
fn picture(v: &SceneView, size: egui::Vec2) -> (egui::ColorImage, scene::geo::Camera) {
    let ctx = egui::Context::default();
    let mut sc = scene::Scene::default();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    let mut out = ctx.run_ui(Default::default(), |ui| {
        sc.paint(&ui.painter_at(rect), rect, v);
    });
    out.textures_delta.clear();
    let cam = sc.built().expect("built").cam;
    (scene::image(v, size, 1.0), cam)
}

/// The middle of a flat face (its corners `q`, in cm) in the picture of `v`: its light, on
/// average and at the most, 0 to 1.
fn face_light(v: &SceneView, size: egui::Vec2, q: [[f32; 3]; 4]) -> (f32, f32) {
    light_on(&picture(v, size), q)
}

/// [`face_light`] in a picture already drawn.
fn light_on((img, cam): &(egui::ColorImage, scene::geo::Camera), q: [[f32; 3]; 4]) -> (f32, f32) {
    let q = q.map(|[x, y, z]| cam.p(scene::geo::v(x, y, z)));
    let (mut sum, mut most, mut n) = (0.0, 0.0f32, 0.0);
    for i in 0..40 {
        for j in 0..12 {
            let (s, t) = (0.12 + 0.76 * i as f32 / 39.0, 0.25 + 0.5 * j as f32 / 11.0);
            let low = q[0] + (q[1] - q[0]) * s;
            let high = q[3] + (q[2] - q[3]) * s;
            let p = low + (high - low) * t;
            let c = img.pixels[p.y as usize * img.size[0] + p.x as usize];
            let l = (0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32) / 255.0;
            sum += l;
            most = most.max(l);
            n += 1.0;
        }
    }
    (sum / n, most)
}

/// The end of the upright's bench is the black lacquer its seat's front is. (A tall light at
/// infinity mirrored alike all over the flat end, and from the upright's camera it lined up:
/// one white side.)
#[test]
fn the_benchs_end_is_the_lacquer_of_its_seat() {
    let _turn = turn();
    scene::set_blocking(true);
    // The bench stands 9 cm further from an upright's keys than from a grand's.
    let mut cases = Vec::from(Room::ALL.map(|r| (Body::Upright, 9.0, r, 1.0f32)));
    cases.push((Body::Upright, 9.0, Room::Studio, 2.0));
    cases.push((Body::Grand, 0.0, Room::Studio, 1.0));
    cases.push((Body::Concert, 0.0, Room::Studio, 1.0));
    for (body, dz, room, k) in cases {
        let v = view(piano(body, Finish::Black, 1.0, false), room, true);
        let size = egui::vec2(597.0, 397.0) * k;
        let (z0, z1) = (38.0 + dz, 70.0 + dz);
        let end = [
            [40.0, 44.0, z1],
            [40.0, 44.0, z0],
            [40.0, 50.0, z0],
            [40.0, 50.0, z1],
        ];
        let front = [
            [-40.0, 44.0, z1],
            [40.0, 44.0, z1],
            [40.0, 50.0, z1],
            [-40.0, 50.0, z1],
        ];
        let ((end, most), (front, _)) = (face_light(&v, size, end), face_light(&v, size, front));
        let said = format!(
            "{body:?} {room:?} at {k}: the end {end:.3} (most {most:.3}), the front {front:.3}"
        );
        eprintln!("{said}");
        assert!(end < front + 0.06 && most < 0.45, "{said}");
        if body == Body::Upright {
            // Its right cheek too: the 2 cm slope behind the arm, filled by the key's
            // highlight, was a white tile.
            let slope = [
                [73.0, 81.0, 3.0],
                [76.0, 81.0, 3.0],
                [76.0, 82.5, 1.5],
                [73.0, 82.5, 1.5],
            ];
            let (slope, most) = face_light(&v, size, slope);
            let said = format!("{room:?} at {k}: the cheek's slope {slope:.3} (most {most:.3})");
            eprintln!("{said}");
            assert!(most < 0.45, "{said}");
        }
    }
}

/// A black grand's fallboard is dark polished wood with one glow on it: dark at both its
/// ends, no brighter than two thirds of the ivories. (The tall light it mirrors stands just
/// past its bass end: a quarter of it was one white plate, cut hard at the cheek.)
#[test]
fn a_black_grands_fallboard_shows_a_glow_with_two_soft_ends() {
    let _turn = turn();
    scene::set_blocking(true);
    for room in [Room::Stage, Room::Hall, Room::Church] {
        for (body, dark) in [(Body::Grand, true), (Body::Concert, false)] {
            let v = view(piano(body, Finish::Black, 1.0, false), room, dark);
            let pic = picture(&v, egui::vec2(597.0, 397.0) * 2.0);
            // Slices 4 cm wide from the bass end to the treble, above the black keys' tops,
            // clear of the emblem in the middle.
            let board: Vec<(f32, f32)> = (0..30)
                .map(|i| -62.0 + 4.0 * i as f32)
                .filter(|x| !(-12.0..8.0).contains(x))
                .map(|x| {
                    let at = |x: f32, y: f32| [x, y, -1.5 - (y - 74.0) * 2.0 / 7.0];
                    let q = [
                        at(x, 77.0),
                        at(x + 4.0, 77.0),
                        at(x + 4.0, 81.0),
                        at(x, 81.0),
                    ];
                    (x, light_on(&pic, q).0)
                })
                .collect();
            let key = |x: f32, z: f32| [x, 74.0, z];
            let ivories = [
                key(-50.0, 14.0),
                key(50.0, 14.0),
                key(50.0, 11.0),
                key(-50.0, 11.0),
            ];
            let ivory = light_on(&pic, ivories).1;
            let most = board.iter().fold(0.0f32, |a, b| a.max(b.1));
            let (first, last) = (board[0].1, board[board.len() - 1].1);
            let step = board
                .windows(2)
                .filter(|w| w[1].0 - w[0].0 < 5.0)
                .map(|w| (w[1].1 - w[0].1).abs())
                .fold(0.0f32, f32::max);
            let said = format!(
                "{body:?} {room:?} dark {dark}: the ends {first:.3} and {last:.3}, the most \
                 {most:.3}, a step {step:.3}, the ivory {ivory:.3}; {board:.2?}"
            );
            eprintln!("{said}");
            assert!(first < 0.25 && last < 0.25, "{said}");
            assert!(most > first + 0.15 && most < ivory * 0.75, "{said}");
            assert!(step < 0.25, "{said}");
            // The case's front board above it has no light of its own (a bright tile stood
            // over the emblem).
            let above = [
                [-40.0, 84.0, 0.0],
                [40.0, 84.0, 0.0],
                [40.0, 88.0, 0.0],
                [-40.0, 88.0, 0.0],
            ];
            let above = light_on(&pic, above).1;
            assert!(above < 0.25, "the board above: {above:.3}; {said}");
        }
    }
}

/// The light of a picture at a point between its pixels, 0 to 1.
fn light_at(img: &egui::ColorImage, p: egui::Pos2) -> f32 {
    let (x, y) = (p.x - 0.5, p.y - 0.5);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let px = |i: usize, j: usize| {
        let c = img.pixels[(y as usize + j) * img.size[0] + x as usize + i];
        (0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32) / 255.0
    };
    (px(0, 0) * (1.0 - fx) + px(1, 0) * fx) * (1.0 - fy)
        + (px(0, 1) * (1.0 - fx) + px(1, 1) * fx) * fy
}

/// The tall lights in a black grand's curved rim: each one smooth band, its sides straight
/// and upright, soft, no whiter than the ivories. (Each strip of the curve drew its own part
/// of the light: grey seams stood at the joints and the sides were wavy.)
#[test]
fn a_black_grands_rim_shows_each_light_as_one_straight_band() {
    use scene::geo::v;
    let _turn = turn();
    scene::set_blocking(true);
    for room in [Room::Stage, Room::Hall, Room::Church] {
        for (body, dark) in [
            (Body::Grand, true),
            (Body::Concert, false),
            (Body::Parlour, true),
        ] {
            let (img, cam) = picture(
                &view(piano(body, Finish::Black, 1.0, false), room, dark),
                egui::vec2(597.0, 397.0) * 2.0,
            );
            // The wall in sight, a point every few millimetres: its foot and its head.
            let o = scene::piano::outline(body, 14);
            let (lo, hi) = (scene::piano::RIM_LO, scene::piano::RIM_HI - 1.4);
            let mut wall = Vec::new();
            for (k, &(x0, z0)) in o.iter().enumerate() {
                let (x1, z1) = o[(k + 1) % o.len()];
                let n = v(z1 - z0, 0.0, x0 - x1);
                // The bentside and the tail, from just behind the keys' arm.
                if cam.facing(v(x0, 80.0, z0), n) && n.x > 0.0 && z0 < -2.0 {
                    wall.extend((0..12).map(|j| {
                        let t = j as f32 / 12.0;
                        let (x, z) = (x0 + (x1 - x0) * t, z0 + (z1 - z0) * t);
                        (cam.p(v(x, lo, z)), cam.p(v(x, hi, z)))
                    }));
                }
            }
            let lit: Vec<f32> = wall
                .iter()
                .map(|&(a, b)| light_at(&img, a + (b - a) * 0.5))
                .collect();
            // The brightest place of each light.
            let mut peaks: Vec<usize> = Vec::new();
            for i in (0..lit.len()).filter(|&i| lit[i] > 0.5) {
                match peaks.last_mut() {
                    Some(p) if wall[i].0.distance(wall[*p].0) < 30.0 => {
                        if lit[i] > lit[*p] {
                            *p = i;
                        }
                    }
                    _ => peaks.push(i),
                }
            }
            assert!(!peaks.is_empty(), "{body:?} {room:?}: no light in the rim");
            for p in peaks {
                let (foot, head) = wall[p];
                let up = head - foot;
                let across = egui::vec2(-up.y, up.x).normalized();
                let row = |t: f32| -> Vec<f32> {
                    (-24..=24)
                        .map(|d| light_at(&img, foot + up * t + across * (d as f32 * 0.5)))
                        .collect()
                };
                let mid = row(0.5);
                // Straight: the band stands in the same place low and high on the wall.
                let lean = [0.3, 0.4, 0.6, 0.7]
                    .iter()
                    .flat_map(|&t| row(t).into_iter().zip(mid.clone()).collect::<Vec<_>>())
                    .map(|(a, b)| (a - b).abs())
                    .fold(0.0f32, f32::max);
                // Smooth: from its brightest place it only falls, to either side.
                let mut seam = 0.0f32;
                for side in [
                    mid[24..].to_vec(),
                    mid[..=24].iter().rev().copied().collect::<Vec<_>>(),
                ] {
                    let mut least = f32::MAX;
                    for l in side.into_iter().take(16) {
                        least = least.min(l);
                        seam = seam.max(l - least);
                    }
                }
                let most = mid.iter().copied().fold(0.0f32, f32::max);
                let wide = |k: f32| mid.iter().filter(|&&l| l > most * k).count();
                let key = |x: f32, z: f32| [x, 74.0, z];
                let ivories = [
                    key(-50.0, 14.0),
                    key(50.0, 14.0),
                    key(50.0, 11.0),
                    key(-50.0, 11.0),
                ];
                let ivory = light_on(&(img.clone(), cam), ivories).1;
                let said = format!(
                    "{body:?} {room:?} dark {dark}, the light at {foot:?}: lean {lean:.3}, \
                     seam {seam:.3}, most {most:.3} (ivory {ivory:.3}), {} of {} half points \
                     full",
                    wide(0.95),
                    wide(0.4)
                );
                eprintln!("{said}");
                assert!(lean < 0.15 && seam < 0.04, "{said}");
                assert!(most < ivory, "{said}");
                assert!(wide(0.95) * 2 <= wide(0.4) + 1, "{said}");
            }
        }
    }
}

/// The keys stand dimly mirrored at the foot of a black grand's fallboard, fading upwards;
/// a walnut one shows none.
#[test]
fn a_black_grands_fallboard_dimly_mirrors_the_keys() {
    let _turn = turn();
    scene::set_blocking(true);
    for (finish, mirrored) in [(Finish::Black, true), (Finish::Walnut, false)] {
        for (room, dark) in [(Room::Stage, true), (Room::Hall, false)] {
            let v = view(piano(Body::Concert, finish, 1.0, false), room, dark);
            let pic = picture(&v, egui::vec2(597.0, 397.0) * 2.0);
            // The treble half, clear of the tall light's glow: how much the light changes
            // along the board at one height.
            let row = |y: f32| {
                let l: Vec<f32> = (0..400)
                    .map(|i| {
                        let x = 25.0 + 25.0 * i as f32 / 399.0;
                        light_at(&pic.0, pic.1.p(scene::geo::v(x, y, -1.5)))
                    })
                    .collect();
                l.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f32>() / 25.0
            };
            let (foot, half, above) = (row(75.6), row(76.4), row(78.6));
            let said =
                format!("{finish:?} {room:?}: {foot:.4} at the foot, {half:.4}, {above:.4} above");
            eprintln!("{said}");
            if mirrored {
                assert!(foot > half && half > above, "{said}");
                assert!(foot > above + 0.01 && foot < 0.2, "{said}");
            } else {
                assert!((foot - above).abs() < 0.01, "{said}");
            }
        }
    }
}

/// The case's front board over a grand's keys is plain in every finish. (It is flat, between
/// two square corners: lit as if it bulged, it had a bright tile over the emblem.)
#[test]
fn a_grands_front_board_has_no_light_of_its_own() {
    let _turn = turn();
    scene::set_blocking(true);
    for finish in [
        Finish::Black,
        Finish::Walnut,
        Finish::Rosewood,
        Finish::White,
        Finish::Maple,
    ] {
        let v = view(piano(Body::Concert, finish, 1.0, false), Room::Stage, true);
        let board = [
            [-40.0, 84.0, 0.0],
            [40.0, 84.0, 0.0],
            [40.0, 88.0, 0.0],
            [-40.0, 88.0, 0.0],
        ];
        let (mean, most) = face_light(&v, egui::vec2(597.0, 397.0) * 2.0, board);
        eprintln!("{finish:?}: the front board {mean:.3}, at the most {most:.3}");
        assert!(most < mean + 0.09, "{finish:?}: {mean:.3}, {most:.3}");
    }
}

/// A white or a maple grand's shading follows its own edges: along the fallboard one height
/// is one shade from end to end (grey wedges stood at its ends, and on maple a pale plate),
/// and along the rim's foot the shade changes without steps (it ran in a sawtooth).
#[test]
fn a_light_grands_boards_and_rim_are_shaded_along_their_edges() {
    use scene::geo::v;
    let _turn = turn();
    scene::set_blocking(true);
    for (finish, room, dark) in [
        (Finish::White, Room::Stage, true),
        (Finish::White, Room::Hall, false),
        (Finish::Maple, Room::Stage, true),
    ] {
        let (img, cam) = picture(
            &view(piano(Body::Concert, finish, 1.0, false), room, dark),
            egui::vec2(597.0, 397.0) * 2.0,
        );
        // Clear of the emblem in the middle.
        let board: Vec<f32> = (0..=56)
            .map(|i| -56.0 + 2.0 * i as f32)
            .filter(|x| x.abs() > 8.0)
            .map(|x| light_at(&img, cam.p(v(x, 78.0, -2.64))))
            .collect();
        let (least, most) = board
            .iter()
            .fold((f32::MAX, 0.0f32), |(a, b), &l| (a.min(l), b.max(l)));
        // The rim just over its foot, every half pixel along the straight of the bentside.
        let o = scene::piano::outline(Body::Concert, 14);
        let mut foot = Vec::new();
        for w in o.windows(2) {
            let ((x0, z0), (x1, z1)) = (w[0], w[1]);
            let mid = v((x0 + x1) * 0.5, 80.0, (z0 + z1) * 0.5);
            if (z1 - z0).abs() > 0.1
                && cam.facing(mid, v(z1 - z0, 0.0, x0 - x1))
                && mid.x > 0.0
                && (-110.0..-20.0).contains(&mid.z)
            {
                let at = |t: f32| {
                    let y = scene::piano::RIM_LO + 1.2;
                    cam.p(v(x0 + (x1 - x0) * t, y, z0 + (z1 - z0) * t))
                };
                let n = (at(0.0).distance(at(1.0)) * 2.0).ceil().max(1.0) as usize;
                foot.extend((0..n).map(|i| light_at(&img, at(i as f32 / n as f32))));
            }
        }
        // How much it goes up and down beyond what it changes over four pixels.
        let rough = foot
            .windows(9)
            .map(|w| {
                let there: f32 = w.windows(2).map(|p| (p[1] - p[0]).abs()).sum();
                there - (w[8] - w[0]).abs()
            })
            .sum::<f32>()
            / foot.len() as f32;
        let said = format!(
            "{finish:?} {room:?} dark {dark}: the fallboard {least:.3} to {most:.3}, the rim's \
             foot {rough:.4} rough over {} points",
            foot.len()
        );
        eprintln!("{said}");
        assert!(foot.len() > 100, "{said}");
        assert!(most - least < 0.05, "{said}");
        // A wood's figure crosses the rim: only a plain finish has a smooth foot.
        assert!(finish != Finish::White || rough < 0.02, "{said}");
    }
}

/// A white bench's top is under white, and brighter than its front and its end: three faces,
/// not one blown shape.
#[test]
fn a_white_benchs_faces_read_apart() {
    let _turn = turn();
    scene::set_blocking(true);
    for (body, dz, room, dark) in [
        (Body::Concert, 0.0, Room::Stage, true),
        (Body::Concert, 0.0, Room::Stage, false),
        (Body::Grand, 0.0, Room::Hall, true),
        (Body::Upright, 9.0, Room::Stage, true),
    ] {
        let v = view(piano(body, Finish::White, 1.0, false), room, dark);
        let pic = picture(&v, egui::vec2(597.0, 397.0) * 2.0);
        let (near, far) = (70.0 + dz, 38.0 + dz);
        let top = [
            [-40.0, 50.0, near],
            [40.0, 50.0, near],
            [40.0, 50.0, far],
            [-40.0, 50.0, far],
        ];
        let front = [
            [-40.0, 44.0, near],
            [40.0, 44.0, near],
            [40.0, 50.0, near],
            [-40.0, 50.0, near],
        ];
        let ((top, most), (front, _)) = (light_on(&pic, top), light_on(&pic, front));
        let said = format!(
            "{body:?} {room:?} dark {dark}: the top {top:.3}, at the most {most:.3}, the \
             front {front:.3}"
        );
        eprintln!("{said}");
        assert!(most < 0.95 && top > front + 0.03, "{said}");
    }
}

/// The picture is drawn in bands of rows, and shows no trace of where they are cut: the same
/// scene cut at other rows is compared pixel by pixel. (Strokes under a pixel wide came out
/// wrong in a band's first two rows: a dotted line across a grand's soundboard.) Shared by
/// one thread or by many, it is the same to the bit.
#[test]
fn a_picture_shows_no_trace_of_the_bands_it_is_drawn_in() {
    use scene::bowed_hold::{Hold, Holder};
    use scene::draw::{render_cut, Cut, CUT};
    let _turn = turn();
    scene::set_blocking(true);
    let size = egui::vec2(597.0, 397.0) * 2.0;
    let bowed = |instrument, hold| Subject::Bowed {
        instrument,
        holder: Holder::of(hold),
    };
    use scene::bowed::Bowed;
    for (name, v) in [
        (
            "a concert grand",
            view(
                piano(Body::Concert, Finish::Black, 1.0, false),
                Room::Stage,
                true,
            ),
        ),
        (
            "a white grand",
            view(
                piano(Body::Grand, Finish::White, 1.0, false),
                Room::Studio,
                false,
            ),
        ),
        ("a kit", view(kit(true), Room::Stage, true)),
        ("a kit by day", view(kit(true), Room::Studio, false)),
        (
            "a cellist",
            view(bowed(Bowed::Cello, Hold::Woman), Room::Stage, true),
        ),
        (
            "a violin",
            view(bowed(Bowed::Violin, Hold::Air), Room::Studio, false),
        ),
    ] {
        let mut sc = scene::Scene::default();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        let mut out = egui::Context::default().run_ui(Default::default(), |ui| {
            sc.paint(&ui.painter_at(rect), rect, &v);
        });
        out.textures_delta.clear();
        let b = sc.built().expect("built");
        let drawn = |rows: u32, spare: u32| {
            let cut = Cut { rows, spare };
            render_cut(&b.list, b.size, (1.0, cut), [0.05; 3], b.gloss).expect("a picture")
        };
        // The most any row differs on average, in levels of 255, among the first rows of a
        // band of either cut and among the others; and the pixels that differ by more than 8.
        let apart = |spare: u32| {
            let (one, two) = (drawn(CUT.rows, spare), drawn(64, spare));
            let wide = one.width() as usize * 4;
            let (mut at, mut off, mut far) = (0.0f32, 0.0f32, 0usize);
            let rows = one.data().chunks(wide).zip(two.data().chunks(wide));
            for (y, (p, q)) in rows.enumerate() {
                let mut sum = 0u32;
                for (p, q) in p.chunks(4).zip(q.chunks(4)) {
                    let d = p
                        .iter()
                        .zip(q)
                        .map(|(a, b)| a.abs_diff(*b))
                        .max()
                        .unwrap_or(0);
                    sum += u32::from(d);
                    far += usize::from(d > 8);
                }
                let mean = sum as f32 * 4.0 / wide as f32;
                let y = y as u32;
                if y >= 64 && (y % CUT.rows < 2 || y % 64 < 2) {
                    at = at.max(mean);
                } else {
                    off = off.max(mean);
                }
            }
            (at, off, far as f32 * 4.0 / one.data().len() as f32)
        };
        let (held, bare) = (apart(CUT.spare), apart(0));
        let said = format!(
            "{name}: where a band begins {:.2} levels, elsewhere {:.2}, {:.3} % of the pixels \
             by more than 8; with no spare rows {:.2}, {:.2}, {:.3} %",
            held.0,
            held.1,
            held.2 * 100.0,
            bare.0,
            bare.1,
            bare.2 * 100.0
        );
        eprintln!("{said}");
        assert!(held.0 < 0.9 && held.0 < bare.0 * 0.35, "{said}");
        assert!(held.2 < 0.002, "{said}");
        let one_thread = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .expect("a pool")
            .install(|| drawn(CUT.rows, CUT.spare));
        assert!(
            one_thread == drawn(CUT.rows, CUT.spare),
            "{name}: by one thread"
        );
    }
}

/// The pick: every piece of the kit drawn is picked at a point of its own outline; the
/// lid, the pair and the room pair of a piano; nothing in the empty room.
#[test]
fn the_pick_answers_what_is_drawn_and_nothing_in_the_empty_room() {
    let _turn = turn();
    let rect = egui::Rect::from_min_size(egui::pos2(20.0, 30.0), SIZE);
    let ctx = egui::Context::default();
    scene::set_blocking(true);
    let mut sc = scene::Scene::default();
    let kv = view(kit(true), Room::Hall, true);
    ctx.run_ui(Default::default(), |ui| {
        let _ = sc.paint(ui.painter(), rect, &kv);
    })
    .textures_delta
    .clear();
    for piece in 0..12u16 {
        let want = Picked::Piece { piece, zone: None };
        let p = sc
            .point_on(want)
            .unwrap_or_else(|| panic!("piece {piece} reachable"));
        assert!(
            matches!(sc.pick(rect, p), Some(Picked::Piece { piece: q, .. }) if q == piece),
            "piece {piece} at {p:?}"
        );
        assert_eq!(
            scene::pick(rect, &kv, p)
                .map(|x| matches!(x, Picked::Piece { piece: q, .. } if q == piece)),
            Some(true)
        );
    }
    for m in 0..12u16 {
        let want = Picked::Mic(cantus_core::OutputId(m));
        assert!(sc.point_on(want).is_some(), "mic {m}");
    }
    assert_eq!(
        sc.pick(rect, rect.min + egui::vec2(4.0, 4.0)),
        None,
        "the empty room"
    );
    let mut sp = scene::Scene::default();
    let pv = view(
        piano(Body::Concert, Finish::Black, 1.0, true),
        Room::Stage,
        true,
    );
    ctx.run_ui(Default::default(), |ui| {
        let _ = sp.paint(ui.painter(), rect, &pv);
    })
    .textures_delta
    .clear();
    assert!(sp.point_on(Picked::Lid).is_some(), "the lid");
    assert!(
        sp.point_on(Picked::Mic(cantus_core::OutputId(1))).is_some(),
        "the pair at the player"
    );
    assert!(
        sp.point_on(Picked::Mic(cantus_core::OutputId(3))).is_some(),
        "the room pair"
    );
    assert_eq!(sp.pick(rect, rect.min + egui::vec2(4.0, 4.0)), None);
}

fn frame(ctx: &egui::Context, sc: &mut scene::Scene, v: Option<&SceneView>, t: f64) -> (u64, bool) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
        time: Some(t),
        predicted_dt: 1.0 / 60.0,
        ..Default::default()
    };
    let mut moving = false;
    let (out, allocs) = counted(|| {
        ctx.run_ui(input, |root| {
            if let Some(v) = v {
                moving = sc.paint(root.painter(), root.max_rect(), v);
            }
        })
    });
    let mut out = out;
    out.textures_delta.clear();
    let repaint = out
        .viewport_output
        .values()
        .any(|o| o.repaint_delay < std::time::Duration::from_secs(1));
    (allocs, moving || repaint)
}

/// At rest: the picture shown is the one asked for; a frame builds nothing, asks for no
/// repaint, and allocates no more than an empty frame — with a selection drawn too.
#[test]
fn at_rest_no_repaint_no_build_and_no_allocation() {
    let _turn = turn();
    scene::set_blocking(true);
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    let mut sc = scene::Scene::default();
    let mut t = 0.0;
    let empty = (0..6)
        .map(|_| {
            t += 1.0 / 60.0;
            frame(&ctx, &mut sc, None, t).0
        })
        .max()
        .unwrap();
    let mut v = view(kit(false), Room::Stage, true);
    v.selected = Some(Picked::Piece {
        piece: 1,
        zone: None,
    });
    v.hovered = Some(Picked::Piece {
        piece: 9,
        zone: None,
    });
    for _ in 0..4 {
        t += 1.0 / 60.0;
        frame(&ctx, &mut sc, Some(&v), t);
    }
    let builds = sc.builds;
    for _ in 0..10 {
        t += 1.0 / 60.0;
        let (allocs, repaint) = frame(&ctx, &mut sc, Some(&v), t);
        assert!(!repaint, "a scene at rest asks for no repaint");
        assert!(
            allocs <= empty + 2,
            "at rest: {allocs} allocations, an empty frame {empty}"
        );
    }
    assert_eq!(sc.builds, builds, "nothing rebuilt at rest");
}

/// A lid drag rebuilds the piano's picture quickly: the build and its picture at 1× and
/// 1.5× (measured here on one thread; the worker does it off the UI's) — the worst lid
/// position, each the best of three, as the kit's test below takes its best of five: one
/// timing alone read a shared runner's hiccup, not the picture.
#[test]
fn a_lid_drag_rebuilds_within_its_budget() {
    let _turn = turn();
    for ppp in [1.0f32, 1.5] {
        let mut worst = 0.0f64;
        for k in 0..6 {
            let v = view(
                piano(Body::Concert, Finish::Black, k as f32 / 5.0, false),
                Room::Stage,
                true,
            );
            let mut best = f64::MAX;
            for _ in 0..3 {
                let t0 = std::time::Instant::now();
                let img = scene::image(&v, SIZE, ppp);
                best = best.min(t0.elapsed().as_secs_f64() * 1e3);
                assert_eq!(img.size[0], (SIZE.x * ppp).round() as usize);
            }
            worst = worst.max(best);
        }
        let base = reference_ms(true, ppp, 3);
        let ratio = worst / base;
        println!(
            "lid drag at {ppp}x: worst build {worst:.0} ms, a closed upright {base:.0} ms \
             (x{ratio:.2})"
        );
        // The open lid against the closed upright timed beside it (L3); the ceiling is
        // generous, the measured ratio is in the report.
        assert!(
            ratio < LID_RATIO,
            "{worst:.0} ms against {base:.0} ms at {ppp}x"
        );
    }
}

/// Tympanum's kit on the stage builds and rasterises quickly (round 40 polish: the stands'
/// hardware — double-braced legs, memory locks, wing bolts, tilters, the hi-hat's clutch —
/// added primitives): the best of five builds (display list only) and of five pictures at
/// 1× and 1.5×, by night and by day, printed for the report.
#[test]
fn the_kit_builds_within_its_budget() {
    let _turn = turn();
    for dark in [true, false] {
        let v = view(kit(false), Room::Stage, dark);
        let mut best_build = f64::MAX;
        let mut ops = 0;
        for _ in 0..5 {
            let t0 = std::time::Instant::now();
            ops = scene::stats(&v, SIZE).ops;
            best_build = best_build.min(t0.elapsed().as_secs_f64() * 1e3);
        }
        for ppp in [1.0f32, 1.5] {
            let mut best = f64::MAX;
            for _ in 0..5 {
                let t0 = std::time::Instant::now();
                let img = scene::image(&v, SIZE, ppp);
                best = best.min(t0.elapsed().as_secs_f64() * 1e3);
                assert_eq!(img.size[0], (SIZE.x * ppp).round() as usize);
            }
            let base = reference_ms(dark, ppp, 5);
            let ratio = best / base;
            println!(
                "kit on the stage (dark {dark}) at {ppp}x: build {best_build:.1} ms \
                 ({ops} ops), picture {best:.1} ms, a closed upright {base:.1} ms \
                 (x{ratio:.2})"
            );
            assert!(
                ratio < KIT_RATIO,
                "{best:.0} ms against {base:.0} ms at {ppp}x"
            );
        }
    }
}

/// Legibility (ADR 0111): the selection's outline — what says what is clicked — reads at
/// least 3:1 in every theme: drawn over a halo of its own (dark or light, whichever stands
/// further from the theme's focus colour), it holds that contrast on any part of any
/// picture. Reported beside it: the focus colour against the picture itself (the median of
/// the outline's points), which the halo makes up for where it is low.
#[test]
fn the_selection_reads_against_the_scene_in_every_theme() {
    let _turn = turn();
    use cantus_ui::kit::appearance::PRESETS;
    use cantus_ui::kit::color::contrast;
    scene::set_blocking(true);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE);
    let mut pictures = Vec::new();
    for dark in [true, false] {
        let v = view(kit(false), Room::Stage, dark);
        let ctx = egui::Context::default();
        let mut sc = scene::Scene::default();
        ctx.run_ui(Default::default(), |ui| {
            let _ = sc.paint(ui.painter(), rect, &v);
        })
        .textures_delta
        .clear();
        let outline: Vec<egui::Pos2> = sc
            .built()
            .expect("a picture")
            .outlines
            .iter()
            .filter(|o| matches!(o.0, scene::display::Part::Piece(1 | 9 | 0)))
            .flat_map(|o| o.2.iter().copied())
            .collect();
        pictures.push((dark, scene::image(&v, SIZE, 1.0), outline));
    }
    for (id, make) in PRESETS {
        let t = make().kit_tokens();
        let halo = scene::halo_for(t.focus);
        let with_halo = contrast(t.focus, halo);
        let (_, img, outline) = pictures.iter().find(|p| p.0 == t.dark).unwrap();
        let mut ratios: Vec<f32> = outline
            .iter()
            .filter_map(|p| {
                let (x, y) = (p.x.round() as usize, p.y.round() as usize);
                (x < img.size[0] && y < img.size[1])
                    .then(|| contrast(t.focus, img.pixels[y * img.size[0] + x]))
            })
            .collect();
        ratios.sort_by(f32::total_cmp);
        let bare = ratios[ratios.len() / 2];
        println!("{id}: {with_halo:.2}:1 on its halo, {bare:.2}:1 on the picture");
        assert!(
            with_halo >= 3.0,
            "{id}: the selection at {with_halo:.2}:1 on its halo"
        );
    }
}
