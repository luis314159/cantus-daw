//! A whole recording through the limiter on several threads, for what is made off line
//! (round 51, `docs/round51/terminus-ceiling.md`): the bytes are those of one unit running
//! from the first sample to the last.
//!
//! The recording is cut into stretches, and each has a unit of its own that starts a second
//! before it. That second is enough for all that only remembers so far: filters, delays, the
//! windows and their averages, which are whole numbers. What can remember from the start is the
//! release (its envelopes and how long it has been working), and that is worked out first for
//! the whole recording, in order: it needs only the level of every sample, which the threads
//! read, and a few sums. What is left, a peak still being let go, is compared at every joint with
//! what the stretch before left there. **A joint that does not match to the bit is not
//! used**: its stretch is made again by the unit that comes from before.
//!
//! The units are [`Terminus`] itself, without its meters.

use super::*;

/// The shortest and the longest stretch, and how long before it its unit starts, in seconds.
const STRETCH_S: [f32; 2] = [4.0, 10.0];
const WARM_S: f32 = 1.0;
/// Frames that fill the detector before its first level counts.
const PRIME: usize = 64;
const BLOCK: usize = 4_096;

/// What of a unit can come from further back than [`WARM_S`], at one frame.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Far {
    env: [u32; 2],
    work: u32,
    held: [i64; 3],
    left: u32,
}

impl Far {
    fn of(t: &Terminus) -> Far {
        Far {
            env: t.r_env.map(f32::to_bits),
            work: t.work.to_bits(),
            held: [t.t_stage[0].held, t.t_stage[1].held, t.safe.held],
            left: t.safe_band.left(),
        }
    }
}

/// The recording: interleaved, one channel or two, and the gain it goes in with (linear).
struct Sound<'a> {
    x: &'a [f32],
    ch: usize,
    drive: f32,
    /// The unit's latency.
    late: usize,
}

impl Sound<'_> {
    fn frames(&self) -> usize {
        self.x.len() / self.ch
    }

    /// Frame `f` as the unit is given it; silence past the end.
    #[inline]
    fn at(&self, f: usize) -> [f32; 2] {
        match self.x.get(f * self.ch..(f + 1) * self.ch) {
            Some(v) => [v[0] * self.drive, v[self.ch - 1] * self.drive],
            None => [0.0; 2],
        }
    }

    /// The unit fed frames `from..to`, and what they ask of it when that is known (`asked`,
    /// and its first frame). What it gives goes to `out`, whose first frame is the
    /// recording's `first`. `None` once `go` says no.
    fn run(
        &self,
        t: &mut Terminus,
        (from, to): (usize, usize),
        asked: Option<(&[[f32; 2]], usize)>,
        (out, first): (&mut [f32], usize),
        go: &(dyn Fn() -> bool + Sync),
    ) -> Option<()> {
        let (mut l, mut r) = ([0f32; BLOCK], [0f32; BLOCK]);
        let mut at = from;
        while at < to {
            if !go() {
                return None;
            }
            let n = BLOCK.min(to - at);
            for i in 0..n {
                [l[i], r[i]] = self.at(at + i);
            }
            let asked = asked.map(|(a, base)| &a[at - base..][..n]);
            t.process_asked(&mut l[..n], &mut r[..n], None, asked);
            for i in 0..n {
                let Some(f) = (at + i).checked_sub(self.late + first) else {
                    continue;
                };
                let Some(o) = out.get_mut(f * self.ch..(f + 1) * self.ch) else {
                    break;
                };
                o[0] = l[i];
                if self.ch > 1 {
                    o[1] = r[i];
                }
            }
            at += n;
        }
        Some(())
    }

    /// What each channel of frames `from..to` asks of the release, dB.
    fn asked(&self, unit: &Terminus, (from, to): (usize, usize)) -> Vec<[f32; 2]> {
        let (ceil_lin, quiet_below) = (unit.derived.0, unit.derived.1);
        debug_assert!(ceil_lin > 0.0);
        let (ceil_db, knee) = (unit.ceiling_db, unit.s.knee_db.max(0.0));
        let mut det = [TruePeak::new(), TruePeak::new()];
        let mut level = |f: usize| {
            let x = self.at(f).map(|x| x * unit.gain);
            if unit.s.true_peak {
                [det[0].push(x[0]), det[1].push(x[1])]
            } else {
                x.map(f32::abs)
            }
        };
        for f in from.saturating_sub(PRIME)..from {
            level(f);
        }
        (from..to)
            .map(|f| {
                level(f).map(|v| {
                    if v > quiet_below {
                        reduction_db(db(v), ceil_db, knee)
                    } else {
                        0.0
                    }
                })
            })
            .collect()
    }
}

/// `x` (interleaved, one channel or two) turned up by `drive` (linear) and limited, on up to `threads`
/// threads, its latency taken back so that nothing moves. `go` is asked now and then, on any
/// of them; `None` once it says no.
///
/// The same to the bit whatever `threads` is. The clipper, the DC filter, the dither and the
/// two levelled monitors are not cut into stretches: with any of them it takes one.
pub fn whole(
    s: &LimSettings,
    sample_rate: f32,
    x: &[f32],
    channels: usize,
    drive: f32,
    threads: usize,
    go: &(dyn Fn() -> bool + Sync),
) -> Option<Vec<f32>> {
    cut(s, sample_rate, (x, channels, drive), threads, go).map(|(out, _)| out)
}

/// [`whole`], and how many stretches had to be made again.
pub(super) fn cut(
    s: &LimSettings,
    sample_rate: f32,
    (x, channels, drive): (&[f32], usize, f32),
    threads: usize,
    go: &(dyn Fn() -> bool + Sync),
) -> Option<(Vec<f32>, usize)> {
    let ch = channels.clamp(1, 2);
    let mut unit = Terminus::new(sample_rate);
    unit.set(s);
    unit.reset();
    unit.derive(unit.ceiling_db);
    let late = unit.latency();
    let sound = Sound { x, ch, drive, late };
    let frames = sound.frames();
    let mut out = vec![0f32; frames * ch];
    let plain = s.clip == 0.0
        && !s.dc_filter
        && DITHER_BITS[s.dither.min(DITHER_BITS.len() - 1)] == 0
        && s.monitor == Monitor::Normal;
    let [least, most] = STRETCH_S.map(|v| (v * unit.sr) as usize);
    let stretch = frames.div_ceil(threads.max(1)).clamp(least, most);
    let warm = (WARM_S * unit.sr) as usize;
    if threads < 2 || !plain || frames <= stretch || stretch <= warm + PRIME {
        unit.meters = s.monitor != Monitor::Normal;
        sound.run(&mut unit, (0, frames + late), None, (&mut out, 0), go)?;
        return Some((out, 0));
    }
    unit.meters = false;
    let release = unit.release();
    // Where stretch `k`'s unit starts to count, and where its sound begins and ends.
    let start = |k: usize| (k * stretch + late).saturating_sub(warm) * usize::from(k > 0);
    let begins = |k: usize| k * stretch + late;
    let ends = |k: usize| ((k + 1) * stretch).min(frames) + late;
    let (mut env, mut work) = ([0f32; 2], 0f32);
    // What the frames from `base` on ask.
    let (mut asked, mut base) = (Vec::<[f32; 2]>::new(), 0);
    let mut before: Option<Terminus> = None;
    let mut again = 0;
    let mut stretches = out.chunks_mut(stretch * ch).enumerate();
    loop {
        let batch: Vec<_> = stretches.by_ref().take(threads).collect();
        let Some(&(first, _)) = batch.first() else {
            break;
        };
        let count = batch.len();
        let last = first + count - 1;
        // What this batch's frames ask, shared out: from where the one before left off.
        let (from, to) = (base + asked.len(), ends(last));
        let share = (to - from).div_ceil(count);
        std::thread::scope(|scope| {
            let all: Vec<_> = (0..count)
                .map(|k| {
                    let (sound, unit) = (&sound, &unit);
                    let part = ((from + k * share).min(to), (from + (k + 1) * share).min(to));
                    scope.spawn(move || sound.asked(unit, part))
                })
                .collect();
            for t in all {
                asked.extend(t.join().expect("a level never fails"));
            }
        });
        // The release where each unit starts; then on to where the next batch's first does.
        let mut from = Vec::with_capacity(count);
        for k in first..=last {
            from.push((env, work));
            let next = if ends(k) == frames + late {
                ends(k)
            } else {
                start(k + 1)
            };
            for req in &asked[start(k) - base..next - base] {
                release.step(&mut env, &mut work, *req);
            }
        }
        let known = Some((&asked[..], base));
        let made: Vec<Option<(Far, Terminus, &mut [f32])>> = std::thread::scope(|scope| {
            let all: Vec<_> = batch
                .into_iter()
                .zip(from)
                .map(|((k, out), (env, work))| {
                    let (sound, mut t) = (&sound, unit.clone());
                    scope.spawn(move || {
                        (t.r_env, t.work) = (env, work);
                        if k > 0 {
                            sound.run(&mut t, (start(k), begins(k)), known, (&mut [], 0), go)?;
                        }
                        let far = Far::of(&t);
                        let part = (if k > 0 { begins(k) } else { 0 }, ends(k));
                        sound.run(&mut t, part, known, (&mut *out, k * stretch), go)?;
                        Some((far, t, out))
                    })
                })
                .collect();
            all.into_iter()
                .map(|t| t.join().expect("a limiter never fails"))
                .collect()
        });
        for (i, made) in made.into_iter().enumerate() {
            let k = first + i;
            let (far, t, out) = made?;
            before = Some(match before {
                Some(mut b) if Far::of(&b) != far => {
                    again += 1;
                    sound.run(&mut b, (begins(k), ends(k)), known, (out, k * stretch), go)?;
                    b
                }
                _ => t,
            });
        }
        let done = start(last + 1).min(base + asked.len());
        asked.drain(..done - base);
        base = done;
    }
    Some((out, again))
}
