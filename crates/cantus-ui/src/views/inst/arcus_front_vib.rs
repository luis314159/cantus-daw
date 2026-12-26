//! The vibrato of a note's first second, as the instrument's own voice makes it (a child of
//! `views::inst::arcus::front`): the delay before it, its rise, its rate and its depth from
//! the family's measured vibrato (`cantus_dsp::arcus::tables::VibSpec`; the first model's
//! `vib_hz` and `vib_ct`) and the settings, for the note's register and dynamic.
//!
//! It is the voice's law (`arcus_voice_step.rs`, `vibrato_model1`, `vibrato_model2` and
//! `age_ramp`) without what no picture can know before the note plays: the small wander from
//! cycle to cycle (`vib.var`), a fast passage (it vibrates less) and a controller's hand on
//! the depth. `arcus_face_e2e.rs` plays
//! a note and holds the picture to the vibrato the engine reports.

use cantus_dsp::arcus::{shape, ArcusSettings, Technique};

/// The note the vibrato is of.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Note {
    pub key: f32,
    /// Its dynamic, 0 … 1.
    pub dynamic: f32,
}

/// A note's vibrato: `delay` seconds without it, then a rise over `rise` seconds to `cents`
/// either side of the note, `hz` cycles a second.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Vib {
    pub delay: f32,
    pub rise: f32,
    pub cents: f32,
    pub hz: f32,
    /// The player's share of a fiddler's late vibrato (`shape::fiddle_vib`), 0 without.
    fiddler: f32,
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Vib {
    /// The vibrato `n` has with the settings `s`. A pluck has none.
    pub fn of(s: &ArcusSettings, n: Note) -> Vib {
        let spec = s.instrument.spec();
        let oct = ((n.key - f32::from(spec.bottom())) / 12.0).max(0.0);
        let d = n.dynamic.clamp(0.0, 1.0);
        let (delay_ms, pp, hz) = if s.model < 2 {
            let widen = (1.0 + 0.12 * oct) * (0.75 + 0.5 * d);
            let hz = spec.vib_hz * (1.0 + 0.03 * oct);
            (s.vib_delay_ms, 2.0 * spec.vib_ct * widen, hz)
        } else {
            let v = spec.vib;
            let (reg, d) = (oct - 1.5, d - 0.5);
            let pp = v.pp_ct
                * (1.0 + v.pp_oct * reg).max(0.3)
                * (1.0 + v.pp_dyn * s.vib_dyn.clamp(0.0, 2.0) * d).max(0.2);
            let hz = v.hz * (1.0 + v.hz_dyn * d) * (1.0 + v.hz_oct * reg);
            // A soft note's vibrato comes in later, a loud one's sooner.
            let delay = s.vib_delay_ms * (1.0 - v.onset_dyn * d).clamp(0.3, 2.5);
            (delay, pp, hz)
        };
        let mut amount = if s.technique == Technique::Pizzicato {
            0.0
        } else {
            1.0
        };
        let mut hz = hz * s.vib_rate;
        // A fiddler's comes late, on a bowed note.
        let bowed = s.model >= 2 && s.technique == Technique::Arco;
        let fiddler = if bowed && shape::fiddler(s) > 0.0 {
            s.player.clamp(0.0, 1.0)
        } else {
            0.0
        };
        // What it settles to, long into the note.
        let (kd, kr) = shape::fiddle_vib(60.0, fiddler);
        amount *= kd;
        hz *= kr;
        Vib {
            delay: 0.001 * delay_ms,
            rise: 0.001 * s.vib_attack_ms.max(1.0),
            cents: 0.5 * pp * s.vib_depth * amount,
            hz,
            fiddler,
        }
    }

    /// How far it swings `t` seconds into the note, cents either side.
    pub fn reach(&self, t: f32) -> f32 {
        let (now, _) = shape::fiddle_vib(t, self.fiddler);
        let (end, _) = shape::fiddle_vib(60.0, self.fiddler);
        self.cents * smooth((t - self.delay) / self.rise) * now / end.max(1e-6)
    }

    /// The pitch over the first second, in cents: `n` steps, `n + 1` points.
    pub fn first_second(&self, n: usize) -> Vec<f32> {
        let dt = 1.0 / n.max(1) as f32;
        let (_, end) = shape::fiddle_vib(60.0, self.fiddler);
        // It is drawn from the note's own pitch as the vibrato comes in.
        let mut phase = 0.0;
        (0..=n)
            .map(|i| {
                let t = i as f32 * dt;
                let y = self.reach(t) * (std::f32::consts::TAU * phase).sin();
                if t >= self.delay {
                    let (_, k) = shape::fiddle_vib(t, self.fiddler);
                    phase += self.hz * k / end.max(1e-6) * dt;
                }
                y
            })
            .collect()
    }
}
