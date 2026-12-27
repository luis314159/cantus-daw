//! The pitch ribbon's law over every setting: the measured cycle is whole and after the rise,
//! crest to crest; the head stands at the unit's phase; the surface wears the colour of the
//! channel above; the measures' words never overlap, in both languages.

use super::super::lcd::{place, placed};
use super::super::Now;
use super::*;
use crate::i18n::Locale;
use crate::kit::skin::boards::{VibransPal, VIBRANS_ROOMS};
use crate::kit::{with_brush, Style};
use cantus_dsp::math;
use cantus_dsp::modfx_clock::DIVISIONS;
use cantus_dsp::modfx_lfo::{LfoSettings, Rate};

const SHAPES: [Shape; 2] = [Shape::Sine, Shape::Triangle];

fn set(rate: Rate, shape: Shape, rise_ms: f32) -> VibransSettings {
    VibransSettings {
        depth_cents: 35.0,
        lfo: LfoSettings {
            rate,
            shape,
            ..LfoSettings::default()
        },
        rise_ms,
        ..VibransSettings::default()
    }
}

/// Every rate the unit can take: the knob's travel, and the note values from 20 to 300 BPM.
fn rates(fine: usize) -> Vec<(Rate, f64)> {
    let mut out: Vec<(Rate, f64)> = (0..=fine)
        .map(|i| 0.2 * math::exp(math::ln(75.0f64) * i as f64 / fine as f64))
        .map(|hz| (Rate::Hz(hz), hz))
        .collect();
    for beats in DIVISIONS {
        for i in 0..=fine / 4 {
            let bpm = 20.0 + 280.0 * i as f64 / (fine / 4) as f64;
            out.push((Rate::Beats(beats), bpm / (60.0 * beats)));
        }
    }
    out
}

fn board() -> Map {
    Map::of(egui::Rect::from_min_size(
        egui::pos2(0.0, 28.0),
        crate::views::fx::board::BOARD,
    ))
}

#[test]
fn the_measured_cycle_is_whole_and_after_the_rise() {
    for (rate, hz) in rates(80) {
        for rise in (0..=20).map(|i| 100.0 * i as f32) {
            for shape in SHAPES {
                let g = Geo::of(&set(rate, shape, rise), hz);
                let (a, b, end) = (g.x(g.a), g.x(g.b), g.x(g.rise));
                let what = format!("{hz} Hz, {rise} ms, {shape:?}: {a} … {b}, rise {end}");
                assert!(a >= end + 6.5, "{what}: into the rise");
                assert!(a > PX0 && b <= PX1 + 0.01, "{what}: out of the picture");
                assert!(((g.b - g.a) * hz - 1.0).abs() < 1e-9, "{what}: one cycle");
                // The arrow at full depth, inside, off the measured cycle's ends.
                assert!(g.dx >= end + 5.9 && g.dx <= PX1 - 7.9, "{what}: {}", g.dx);
                assert!(!(a - 5.0..=b + 5.0).contains(&g.dx), "{what}: {}", g.dx);
                assert!(g.end() / g.step() <= 7.2, "{what}: the seconds");
            }
        }
    }
}

#[test]
fn the_measured_cycle_goes_crest_to_crest() {
    for (rate, hz) in rates(24) {
        for shape in SHAPES {
            let vs = set(rate, shape, 400.0);
            let g = Geo::of(&vs, hz);
            for t in [g.a, g.b] {
                let (l, _) = pitch_at(&vs, t * g.f);
                if shape == Shape::Sine {
                    assert!(l.abs() > 0.999, "{hz} Hz: {l} at a crest");
                } else {
                    // A triangle's pitch jumps from one of its two to the other.
                    let before = pitch_at(&vs, t * g.f - 0.01).0;
                    let after = pitch_at(&vs, t * g.f + 0.01).0;
                    assert!(before * after < -0.9, "{hz} Hz: {before} to {after}");
                }
            }
        }
    }
}

#[test]
fn the_head_stands_in_the_measured_cycle_at_the_units_phase() {
    for (rate, hz) in rates(24) {
        for shape in SHAPES {
            let mut vs = set(rate, shape, 400.0);
            vs.spread = 0.25;
            let g = Geo::of(&vs, hz);
            for phase in [0.0, 0.25, 0.5, 0.75] {
                let now = Now {
                    phase: [phase, (phase + 0.25) % 1.0],
                    rise: 1.0,
                    hz: 440.0,
                };
                let (x, [left, right]) = place(&vs, &g, &now);
                let (a, b) = (g.x(g.a), g.x(g.b));
                assert!((a - 0.01..=b + 0.01).contains(&x), "{x} in {a} … {b}");
                let c = g.turn(phase) * g.f;
                let off = (c - phase).rem_euclid(1.0);
                assert!(!(1e-6..=1.0 - 1e-6).contains(&off), "{phase}: {off}");
                // On the ribbon there, at full depth: the unit's own law.
                let (l, r) = pitch_at(&vs, c + 1e-6);
                let (l, r) = (CY - l * g.reach, CY - r * g.reach);
                if shape == Shape::Sine {
                    assert!((left - l).abs() < 0.1 && (right - r).abs() < 0.1);
                }
            }
            // While the depth arrives it rides the rise.
            let now = Now {
                phase: [0.5, 0.75],
                rise: 0.5,
                hz: 440.0,
            };
            let (x, [left, _]) = place(&vs, &g, &now);
            assert!((x - g.x(0.2)).abs() < 0.01, "half way up the rise");
            assert!((left - CY).abs() <= 0.5 * g.reach + 0.01);
        }
    }
}

#[test]
fn the_surface_wears_the_channel_above() {
    let m = board();
    for shape in SHAPES {
        for spread in [0.05f32, 0.25, 0.5] {
            let mut vs = set(Rate::Hz(5.5), shape, 400.0);
            vs.spread = spread;
            let g = Geo::of(&vs, 5.5);
            let mut c = Curves::default();
            c.lay(&vs, &g, &m);
            assert!(c.sides.iter().any(|q| q.left) && c.sides.iter().any(|q| !q.left));
            let mut from = 0;
            for side in &c.sides {
                assert_eq!(side.from, from, "no gap");
                from = side.to;
                for &[x, l, r] in &c.surface[side.from..side.to] {
                    let up = if side.left { r - l } else { l - r };
                    assert!(up > -0.03, "{shape:?} {spread} at {x}: {l}, {r}");
                }
            }
            assert_eq!(from, c.surface.len(), "all of it");
            // Its edges are the two lines, and time never goes back.
            for line in &c.lines {
                assert!(line.windows(2).all(|w| w[1].x >= w[0].x));
            }
            // Nothing is worked out again for the same settings.
            let laid = c.of;
            c.lay(&vs, &g, &m);
            assert_eq!(c.of, laid);
        }
    }
    // Both channels alike: no surface.
    let vs = set(Rate::Hz(5.5), Shape::Sine, 400.0);
    let mut c = Curves::default();
    c.lay(&vs, &Geo::of(&vs, 5.5), &m);
    assert!(c.sides.is_empty());
}

#[test]
fn the_measures_never_overlap_in_either_language() {
    let ctx = egui::Context::default();
    crate::design::install_fonts(&ctx);
    crate::design::install_style(&ctx);
    let m = board();
    let mut failures = Vec::new();
    for locale in [Locale::En, Locale::Es] {
        crate::i18n::set_thread_locale(locale);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let t = crate::kit::tokens::current();
            let s = Style::new(t).scaled(m.k);
            let p = VibransPal::pick(&VIBRANS_ROOMS, &t);
            let mut buf = String::new();
            with_brush(ui.painter(), |b| {
                for (rate, hz) in rates(16) {
                    for (rise, depth) in [(0.0, 100.0), (5.0, 1.0), (400.0, 35.0), (2000.0, 100.0)]
                    {
                        let mut vs = set(rate, Shape::Sine, rise);
                        vs.depth_cents = depth;
                        let g = Geo::of(&vs, hz);
                        let (what, at, wide, n) = placed(b, &s, &m, &p, &vs, &g, &mut buf);
                        assert_eq!(n, if rise > 0.0 { 3 } else { 2 });
                        let mut from = PX0 - APART;
                        for ((q, at), wide) in what.into_iter().zip(at).zip(wide).take(n) {
                            let (x0, x1) = (at - 0.5 * wide, at + 0.5 * wide);
                            if x0 < from + APART - 0.5 || x1 > PX1 + 0.5 {
                                failures.push(format!(
                                    "{locale:?} {rate:?} {hz} Hz, {rise} ms: {q:?} {x0} … {x1}"
                                ));
                            }
                            from = x1;
                        }
                    }
                }
            });
        });
        out.textures_delta.clear();
    }
    crate::i18n::set_thread_locale(Locale::En);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
