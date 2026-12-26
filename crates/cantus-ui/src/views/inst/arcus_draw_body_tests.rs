//! What the live overlay paints, drawn alone on black (a child of `arcus_draw_body`): the
//! bow's hair is one straight ribbon to a fraction of a pixel at every scale, and with
//! nobody in the picture nothing of it is a piece of a hand.

use super::*;
use crate::scene::bowed_hold::{Hold, Holder, StopShow};
use crate::scene::{Room, SceneBackend, Subject, Want};
use cantus_dsp::arcus::tables::Instrument;

/// Black behind the overlay.
const GROUND: Color32 = Color32::BLACK;

/// `paint` on black, in the picture of `b` held by `hold`, `size` points large at `ppp`.
fn overlay(
    b: Bowed,
    hold: Hold,
    technique: Technique,
    size: Vec2,
    ppp: f32,
    mut paint: impl FnMut(&mut Brush, &View, &Play),
) -> crate::raster::Canvas {
    let holder = Holder::of(hold);
    let built = crate::scene::build(&Want {
        subject: Subject::Bowed {
            instrument: b,
            holder,
        },
        room: Room::Studio,
        look: Default::default(),
        dark: true,
        size,
        ppp,
        backend: SceneBackend::Vector,
        frame: None,
        quick: false,
    });
    let v = View {
        cam: built.cam,
        origin: Pos2::ZERO,
        k: Vec2::splat(1.0),
    };
    let (instrument, key, string) = match b {
        Bowed::Cello => (Instrument::Cello, 57.0, 2),
        Bowed::Bass => (Instrument::Bass, 41.0, 2),
        Bowed::Violin => (Instrument::Violin, 74.0, 2),
        Bowed::Viola => (Instrument::Viola, 66.0, 2),
    };
    let fs = ArcusSettings {
        instrument,
        technique,
        ..Default::default()
    };
    let n = Now {
        live: true,
        key,
        string,
        beta: 0.1,
        force: 1.6,
        speed: 0.0,
        dynamic: 0.6,
        level: 0.35,
        sticking: true,
        lo: 0.5,
        hi: 2.1,
    };
    let rig = crate::scene::bowed::rig_for(b, holder);
    let pl = Play {
        b,
        rig: &rig,
        fs: &fs,
        n: &n,
        travel: 0.5,
        time: 0.0,
        vibrato: 0.0,
        lit: Color32::from_rgb(232, 184, 75),
        holder,
        stop: StopShow::Finger,
        hand: 3.0,
        light: false,
        accent: Color32::from_rgb(92, 175, 233),
        concert: false,
    };
    let ctx = egui::Context::default();
    crate::raster::shoot(&ctx, size, ppp, 2, None, |ui| {
        let all = Rect::from_min_size(Pos2::ZERO, size);
        let p = ui.painter_at(all);
        p.rect_filled(all, 0.0, GROUND);
        let mut br = Brush::default();
        br.begin(p.ctx());
        paint(&mut br, &v, &pl);
        br.flush(&p);
    })
}

/// How far the points `at` stand from the straight line that fits them best, at most.
fn off_line(at: &[(f32, f32)]) -> f32 {
    let m = at.len() as f32;
    let (mx, my) = at
        .iter()
        .fold((0.0, 0.0), |a, p| (a.0 + p.0 / m, a.1 + p.1 / m));
    let (xy, xx) = at.iter().fold((0.0, 0.0), |a, p| {
        (a.0 + (p.0 - mx) * (p.1 - my), a.1 + (p.0 - mx) * (p.0 - mx))
    });
    let slope = xy / xx.max(1e-6);
    at.iter()
        .map(|p| (p.1 - my - slope * (p.0 - mx)).abs())
        .fold(0.0, f32::max)
}

/// The hair's edge away from the stick, read to a fraction of a pixel from how much of its
/// last pixel it covers, is a straight line on either side of the string: filled whole
/// pixels at a time it stood half a pixel off, in steps the length of the bow.
#[test]
fn the_bows_hair_is_one_straight_ribbon_at_every_scale() {
    let mut worst = 0.0f32;
    for b in [Bowed::Cello, Bowed::Bass, Bowed::Violin, Bowed::Viola] {
        for (k, ppp) in [(1.0f32, 1.0f32), (1.25, 1.0), (2.0, 1.0), (1.0, 2.0)] {
            // That edge at the frog, the middle and the tip, and the way out from it.
            let (mut ends, mut out) = ([Pos2::ZERO; 3], Vec2::ZERO);
            let size = Vec2::new(592.0, 429.0) * k;
            let shot = overlay(b, Hold::Air, Technique::Arco, size, ppp, |br, v, pl| {
                let i = pl.n.string;
                let [_, bridge, nut] = pl.rig.strings[i];
                let contact = bridge + (nut - bridge) * 0.1;
                let (frog, dir, n) = bow(br, v, pl, contact, i);
                let (hair, ribbon) = measures(pl.b);
                let side = (nut - bridge).norm() * (ribbon * 0.5);
                let stick = v.p(contact + n) - v.p(contact);
                let to = v.p(contact + side) - v.p(contact - side);
                let side = if to.dot(stick) < 0.0 { side } else { -side };
                out = v.p(contact + side) - v.p(contact - side);
                ends = [0.0, 0.5, 1.0].map(|t| v.p(frog + dir * (hair * t) + side));
            });
            // Read along the pixels' rows or columns, whichever cross it (a violin's bow
            // stands, a cello's lies): `u` along it, `w` across.
            let way = ends[2] - ends[0];
            let lies = way.x.abs() > way.y.abs();
            let uw = |p: Vec2| if lies { (p.x, p.y) } else { (p.y, p.x) };
            let far = if lies { shot.width } else { shot.height } as f32;
            let sign = uw(out).1.signum();
            let ends = ends.map(|p| uw(p.to_vec2() * ppp));
            for (from, to) in [(ends[0], ends[1]), (ends[1], ends[2])] {
                let (from, to) = if from.0 < to.0 {
                    (from, to)
                } else {
                    (to, from)
                };
                let reach = to.0 - from.0;
                // Clear of the frog, the head and the bend at the string, in the picture.
                let u0 = (from.0 + 0.25 * reach).max(2.0);
                let u1 = (to.0 - 0.25 * reach).min(far - 2.0);
                let mut edge = Vec::new();
                for u in (u0.ceil() as usize)..(u1.max(0.0) as usize) {
                    let t = (u as f32 + 0.5 - from.0) / reach;
                    let w = from.1 + (to.1 - from.1) * t + sign * 6.0 * k * ppp;
                    let lit = |w: f32| {
                        let w = w as usize;
                        let (x, y) = if lies { (u, w) } else { (w, u) };
                        f32::from(shot.pixel(x, y)[0])
                    };
                    // In from the black outside it to where its edge is half covered.
                    let half = 0.5 * f32::from(pal::HAIR_SHADE[0]);
                    let mut at = w.floor();
                    while (at - w).abs() < 30.0 * k * ppp && lit(at - sign) < half {
                        at -= sign;
                    }
                    let part = (half - lit(at)) / (lit(at - sign) - lit(at)).max(1.0);
                    edge.push((u as f32, at + 0.5 - sign * part));
                }
                let said = format!("{b:?} at {k} x{ppp}");
                assert!(edge.len() > 20, "{said}: {} read", edge.len());
                let off = off_line(&edge);
                eprintln!("{said}: the hair's edge {off:.2} px off a line");
                worst = worst.max(off);
            }
        }
    }
    assert!(worst < 0.25, "the hair's edge {worst:.2} px off a line");
}

/// How many pixels are a finger's skin.
fn flesh(shot: &crate::raster::Canvas) -> usize {
    (0..shot.width * shot.height)
        .filter(|i| {
            let p = shot.pixel(i % shot.width, i / shot.width);
            pal::SKIN.iter().zip(p).all(|(a, b)| a.abs_diff(b) < 16)
        })
        .count()
}

/// With nobody in the picture the stopped note is a bead of the string's light, and so is
/// the point it is plucked from: nothing is a finger's skin (a finger drawn there is).
#[test]
fn with_nobody_there_is_no_finger() {
    let s = Style::plain();
    let size = Vec2::new(592.0, 429.0);
    let mut most = 0;
    for b in [Bowed::Cello, Bowed::Bass, Bowed::Violin, Bowed::Viola] {
        let finger = flesh(&overlay(
            b,
            Hold::Air,
            Technique::Arco,
            size,
            2.0,
            |br, v, pl| {
                let [_, bridge, nut] = pl.rig.strings[pl.n.string];
                let (at, ex) = (bridge.lerp(nut, 0.7), pl.rig.pose.ex);
                fingertip(br, v, at, at + ex * 1.5, at + ex * 4.0, 0.78, false);
            },
        ));
        assert!(finger > 12, "{b:?}: a finger reads as one, {finger} px");
        for technique in [Technique::Arco, Technique::Pizzicato, Technique::Tremolo] {
            let n = flesh(&overlay(b, Hold::Air, technique, size, 2.0, |br, v, pl| {
                live(br, v, pl, &s)
            }));
            eprintln!("{b:?} {technique:?}: {n} px of skin (a finger alone {finger})");
            most = most.max(n);
        }
    }
    assert!(most < 4, "{most} px of skin with nobody there");
}
