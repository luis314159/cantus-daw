//! Fluctus's shape library (round 51, ADR 0194): the factory's shapes as data, and a
//! shape — the factory's or the user's own — put on a Fluctus as **one command** with its
//! exact inverse (one step of undo). The user's own shapes live as files in the data folder
//! (`cantus-ui`'s `fluctus_shapes`), across projects, as presets do: saving one changes no
//! project, so it is no command.
//!
//! A shape is its points over one cycle: `[x, y, tension, segment shape]` each, `x` and `y`
//! in 0 … 1, the tension −1 … 1, the segment's shape one of the automation editor's six
//! (0 curve, 1 S-curve, 2 hold, 3 stairs, 4 pulse, 5 wave). Point `n` of a shape is the
//! curve's point `n`; the curve's other points are taken away (cleared, or switched off
//! where their default is on), so a sparse spec stays small.

use super::fluctus::{params, point_keys, POINTS};
use crate::{Command, EffectId, StripId};

/// One point of a shape: x, y, tension, the segment's shape.
pub type ShapePoint = [f32; 4];

/// A factory shape: its id (kept in files and tests), its name's and its group's keys, its
/// points.
#[derive(Copy, Clone, Debug)]
pub struct FactoryShape {
    pub id: &'static str,
    pub name_key: &'static str,
    pub group_key: &'static str,
    pub points: &'static [ShapePoint],
}

const HOLD: f32 = 2.0;
const S: f32 = 1.0;

/// The factory's shapes, in the library's order: pumps, gates, motion.
pub const FACTORY: &[FactoryShape] = &[
    FactoryShape {
        id: "pump",
        name_key: "fluctus.lib.pump",
        group_key: "fluctus.lib.g.pump",
        // The default curve: down on the beat, a quick rise, held from half way.
        points: &[[0.0, 0.0, -0.6, 0.0], [0.5, 1.0, 0.0, HOLD]],
    },
    FactoryShape {
        id: "pump_soft",
        name_key: "fluctus.lib.pump_soft",
        group_key: "fluctus.lib.g.pump",
        points: &[[0.0, 0.3, -0.3, 0.0], [0.65, 1.0, 0.0, HOLD]],
    },
    FactoryShape {
        id: "gate",
        name_key: "fluctus.lib.gate",
        group_key: "fluctus.lib.g.gate",
        points: &[[0.0, 1.0, 0.0, HOLD], [0.5, 0.0, 0.0, HOLD]],
    },
    FactoryShape {
        id: "trance",
        name_key: "fluctus.lib.trance",
        group_key: "fluctus.lib.g.gate",
        points: &[
            [0.0, 1.0, 0.0, HOLD],
            [0.1875, 0.0, 0.0, HOLD],
            [0.25, 1.0, 0.0, HOLD],
            [0.375, 0.0, 0.0, HOLD],
            [0.5, 1.0, 0.0, HOLD],
            [0.6875, 0.0, 0.0, HOLD],
            [0.75, 1.0, 0.0, HOLD],
            [0.875, 0.0, 0.0, HOLD],
        ],
    },
    FactoryShape {
        id: "swell",
        name_key: "fluctus.lib.swell",
        group_key: "fluctus.lib.g.motion",
        points: &[[0.0, 0.0, 0.5, 0.0], [0.9375, 1.0, 0.0, HOLD]],
    },
    FactoryShape {
        id: "fade",
        name_key: "fluctus.lib.fade",
        group_key: "fluctus.lib.g.motion",
        points: &[[0.0, 1.0, -0.5, 0.0], [0.9375, 0.0, 0.0, HOLD]],
    },
    FactoryShape {
        id: "stutter",
        name_key: "fluctus.lib.stutter",
        group_key: "fluctus.lib.g.motion",
        points: &[
            [0.0, 1.0, 0.0, HOLD],
            [0.0625, 0.0, 0.0, HOLD],
            [0.125, 1.0, 0.0, HOLD],
            [0.1875, 0.0, 0.0, HOLD],
            [0.25, 1.0, 0.0, HOLD],
            [0.3125, 0.0, 0.0, HOLD],
            [0.375, 1.0, 0.0, HOLD],
        ],
    },
    FactoryShape {
        id: "wave",
        name_key: "fluctus.lib.wave",
        group_key: "fluctus.lib.g.motion",
        points: &[[0.0, 0.0, 0.0, S], [0.5, 1.0, 0.0, S]],
    },
];

/// The factory's shape `id`.
pub fn factory(id: &str) -> Option<&'static FactoryShape> {
    FACTORY.iter().find(|s| s.id == id)
}

/// A shape's points made safe: at most [`POINTS`], each field in its range, finite.
pub fn sanitize(points: &[ShapePoint]) -> Vec<ShapePoint> {
    let f = |v: f32, lo: f32, hi: f32, or: f32| {
        if v.is_finite() {
            v.clamp(lo, hi)
        } else {
            or
        }
    };
    points
        .iter()
        .take(POINTS)
        .map(|p| {
            [
                f(p[0], 0.0, 1.0, 0.0),
                f(p[1], 0.0, 1.0, 1.0),
                f(p[2], -1.0, 1.0, 0.0),
                f(p[3], 0.0, 5.0, 0.0).round(),
            ]
        })
        .collect()
}

/// The edits that put `points` on a Fluctus: every field of the shape's points, and every
/// other point taken away (`None` clears a field back to its default; a point whose default
/// is used is switched off).
pub fn shape_edits(points: &[ShapePoint]) -> Vec<(&'static str, Option<f32>)> {
    let pts = sanitize(points);
    let keys = point_keys();
    let infos = params();
    let mut out = Vec::with_capacity(POINTS * 5);
    for (n, k) in keys.iter().enumerate() {
        if let Some(p) = pts.get(n) {
            out.push((k[0], Some(1.0)));
            for f in 0..4 {
                out.push((k[f + 1], Some(p[f])));
            }
        } else {
            let on_by_default = infos
                .iter()
                .find(|i| i.key == k[0])
                .is_some_and(|i| i.default >= 0.5);
            out.push((k[0], on_by_default.then_some(0.0)));
            for key in &k[1..] {
                out.push((*key, None));
            }
        }
    }
    out
}

/// Put `points` on the Fluctus `effect` of `strip`: one command, one step of undo.
pub fn shape_command(strip: StripId, effect: EffectId, points: &[ShapePoint]) -> Command {
    let commands = shape_edits(points)
        .into_iter()
        .map(|(key, v)| match v {
            Some(value) => Command::SetEffectParam {
                strip,
                effect,
                key: key.to_string(),
                value,
            },
            None => Command::ClearEffectParam {
                strip,
                effect,
                key: key.to_string(),
            },
        })
        .collect();
    Command::Batch {
        label_key: "cmd.fluctus_shape".into(),
        commands,
    }
}

/// The shape a Fluctus's points are now, if it is one of `shapes` (the library marks it):
/// the same points, in the same order of place, each within a hair.
pub fn matches(now: &[ShapePoint], shape: &[ShapePoint]) -> bool {
    if now.len() != shape.len() {
        return false;
    }
    let mut a: Vec<ShapePoint> = now.to_vec();
    let mut b: Vec<ShapePoint> = sanitize(shape);
    a.sort_by(|p, q| p[0].total_cmp(&q[0]));
    b.sort_by(|p, q| p[0].total_cmp(&q[0]));
    a.iter()
        .zip(&b)
        .all(|(p, q)| p.iter().zip(q).all(|(x, y)| (x - y).abs() < 1e-4))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_factory_shape_fits_and_starts_at_the_cycle() {
        for s in FACTORY {
            assert!(!s.points.is_empty() && s.points.len() <= POINTS, "{}", s.id);
            assert_eq!(s.points[0][0], 0.0, "{} starts at 0", s.id);
            assert_eq!(sanitize(s.points), s.points.to_vec(), "{} in range", s.id);
            assert!(
                s.points.windows(2).all(|w| w[0][0] < w[1][0]),
                "{} in order",
                s.id
            );
        }
    }

    #[test]
    fn a_shape_names_every_point_field_once() {
        let e = shape_edits(FACTORY[3].points);
        assert_eq!(e.len(), POINTS * 5);
        let mut keys: Vec<&str> = e.iter().map(|(k, _)| *k).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), POINTS * 5);
        // The pump's second point is used by default: a one-point shape switches it off.
        let one = shape_edits(&[[0.0, 0.5, 0.0, 0.0]]);
        assert!(one.contains(&("p1.on", Some(0.0))));
        assert!(one.contains(&("p2.on", None)));
    }

    #[test]
    fn wild_points_are_made_safe() {
        let p = sanitize(&[[f32::NAN, 2.0, -3.0, 9.7]; 20]);
        assert_eq!(p.len(), POINTS);
        assert_eq!(p[0], [0.0, 1.0, -1.0, 5.0]);
    }
}
