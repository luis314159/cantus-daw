//! What happens to the rendered samples before they are encoded: the channels, the
//! sample rate (the engine's windowed-sinc converter), loudness and its true-peak
//! ceiling, and the cut to integers with dither.

use crate::settings::{Dither, Loudness};
use cantus_dsp::terminus::loudness::{column_len, ColumnLoudness, KWeighting};
use cantus_dsp::terminus::{Ditherer, LimSettings, Shaping, Terminus};
use cantus_dsp::true_peak_exact::ExactPeak;

/// Interleaved audio at a rate.
#[derive(Clone, Debug, PartialEq)]
pub struct Audio {
    pub rate: u32,
    pub channels: u16,
    pub samples: Vec<f32>,
}

impl Audio {
    pub fn frames(&self) -> usize {
        self.samples.len() / self.channels.max(1) as usize
    }

    pub fn seconds(&self) -> f64 {
        self.frames() as f64 / self.rate.max(1) as f64
    }

    /// The largest sample, linear.
    pub fn peak(&self) -> f32 {
        self.samples.iter().fold(0f32, |m, x| m.max(x.abs()))
    }
}

/// Mono or stereo. Stereo to mono is the sides summed at half each, so a centred sound
/// keeps its level; mono to stereo is the one channel on both sides.
pub fn to_channels(a: Audio, channels: u16) -> Audio {
    match (a.channels, channels) {
        (from, to) if from == to => a,
        (2, 1) => Audio {
            rate: a.rate,
            channels: 1,
            samples: a
                .samples
                .chunks_exact(2)
                .map(|f| 0.5 * (f[0] + f[1]))
                .collect(),
        },
        (1, 2) => Audio {
            rate: a.rate,
            channels: 2,
            samples: a.samples.iter().flat_map(|x| [*x, *x]).collect(),
        },
        // Anything else: the first two channels (the engine renders mono or stereo).
        (from, to) => {
            let from = from.max(1) as usize;
            let frames: Vec<f32> = a
                .samples
                .chunks_exact(from)
                .flat_map(|f| {
                    let l = f[0];
                    let r = *f.get(1).unwrap_or(&l);
                    if to == 1 {
                        vec![0.5 * (l + r)]
                    } else {
                        vec![l, r]
                    }
                })
                .collect();
            Audio {
                rate: a.rate,
                channels: to,
                samples: frames,
            }
        }
    }
}

/// Convert to `to` Hz with the engine's converter (Kaiser-windowed sinc, ≈100 dB of
/// rejection, its band edge at 95 % of the narrower Nyquist). Same rate: untouched.
pub fn resample(a: Audio, to: u32) -> Audio {
    if a.rate == to {
        return a;
    }
    let samples =
        cantus_engine::samples::resample::resample(&a.samples, a.channels as usize, a.rate, to);
    Audio {
        rate: to,
        channels: a.channels,
        samples,
    }
}

/// How much higher than it reads a true peak is said to be, dB: more than twice what the
/// exact reader was seen to miss (0.002 dB, against the whole file rebuilt at once, with
/// noise up to half the rate), so that a report is never kinder than its file.
const SAID_DB: f32 = 0.005;
/// How far under the ceiling a file is held, dB: room for that and for a rounding.
const UNDER_DB: f32 = 0.006;

/// Integrated loudness (LUFS, `None` when the gates leave nothing — silence or under
/// 400 ms of sound) and the true peak (dBTP), read exactly: the waveform between the
/// samples up to half the rate (`cantus_dsp::true_peak_exact`), where a live meter's short
/// filter can read 0.2 dB low (round 51).
///
/// A mono file is measured **as dual mono**, as it is heard — the one channel from both
/// speakers — so "−16 LUFS" means the same loudness for a mono podcast and a stereo song
/// (BS.1770's single channel would read 3 dB lower; AES TD1004's −19 LUFS mono is this
/// same level).
pub fn measure(a: &Audio) -> (Option<f64>, f32) {
    let peak = true_peak(&mut ExactPeak::new(), a, &mut || false);
    (integrated(a), peak.unwrap_or(f32::NEG_INFINITY))
}

/// The meter's integrated loudness (`terminus::loudness::LoudnessMeter`) without its true
/// peak, which this module reads its own way.
fn integrated(a: &Audio) -> Option<f64> {
    let rate = a.rate as f32;
    let ch = a.channels.max(1) as usize;
    let len = column_len(rate);
    let mut k = [KWeighting::new(rate), KWeighting::new(rate)];
    let mut columns = ColumnLoudness::new();
    for column in a.samples.chunks_exact(len * ch) {
        let mut sum = 0f64;
        for f in column.chunks_exact(ch) {
            let l = k[0].tick(f[0] as f64);
            let r = if ch == 1 { l } else { k[1].tick(f[1] as f64) };
            sum += l * l + r * r;
        }
        columns.push(sum / len as f64);
    }
    columns.integrated()
}

/// `a`'s true peak, dBTP (−∞ for silence); `None` when cancelled.
fn true_peak(reader: &mut ExactPeak, a: &Audio, cancel: &mut dyn FnMut() -> bool) -> Option<f32> {
    let p = reader.read(&a.samples, a.channels as usize, &mut || !cancel())?;
    Some(if p > 0.0 {
        20.0 * cantus_dsp::math::log10(p)
    } else {
        f32::NEG_INFINITY
    })
}

/// What loudness normalisation did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Normalised {
    /// As mixed, LUFS.
    pub measured_lufs: Option<f64>,
    pub measured_dbtp: f32,
    /// The gain applied, dB.
    pub gain_db: f32,
    /// The limiter held the peaks at the ceiling.
    pub limited: bool,
    /// As written, LUFS and dBTP: the file's own samples, cut to its bits and dithered
    /// ([`settle`]), read exactly and never said lower than they are. An MP3 or an Ogg is
    /// read before its encoder, whose ringing can put the decoded peak higher.
    pub lufs: Option<f64>,
    pub dbtp: f32,
}

impl Normalised {
    /// The true peak as a figure to show: to the hundredth, rounded up, so that rounding
    /// does not make it kinder than the file either.
    pub fn dbtp_said(&self) -> String {
        if self.dbtp.is_finite() {
            format!("{:.2}", (self.dbtp as f64 * 100.0).ceil() / 100.0 + 0.0)
        } else {
            "−∞".to_string()
        }
    }
}

/// The most gain normalisation adds, dB: a near-silent mix is not raised into noise.
pub const MAX_GAIN_DB: f32 = 30.0;

fn scale(samples: &mut [f32], db: f32) {
    let g = cantus_dsp::math::powf(10f32, db / 20.0);
    samples.iter_mut().for_each(|x| *x *= g);
}

/// `a` raised or lowered by `gain_db` and held under `ceiling` dBTP by Terminus (clean
/// style, true-peak detection, its latency taken back so nothing moves).
fn limited(
    a: &Audio,
    gain_db: f32,
    ceiling: f32,
    cancel: &mut dyn FnMut() -> bool,
) -> Option<Audio> {
    let mut t = Terminus::new(a.rate as f32);
    t.set(&LimSettings {
        ceiling_db: ceiling,
        true_peak: true,
        lookahead_ms: 5.0,
        ..LimSettings::default()
    });
    t.reset();
    let lat = t.latency();
    let ch = a.channels.max(1) as usize;
    let frames = a.frames();
    let g = cantus_dsp::math::powf(10f32, gain_db / 20.0);
    let mut out = vec![0f32; a.samples.len()];
    const CHUNK: usize = 4096;
    let (mut l, mut r) = (vec![0f32; CHUNK], vec![0f32; CHUNK]);
    let mut at = 0usize;
    while at < frames + lat {
        if cancel() {
            return None;
        }
        let n = CHUNK.min(frames + lat - at);
        for i in 0..n {
            let f = at + i;
            if f < frames {
                l[i] = a.samples[f * ch] * g;
                r[i] = a.samples[f * ch + ch - 1] * g;
            } else {
                l[i] = 0.0;
                r[i] = 0.0;
            }
        }
        t.process(&mut l[..n], &mut r[..n], None);
        for i in 0..n {
            let Some(f) = (at + i).checked_sub(lat) else {
                continue;
            };
            if f >= frames {
                break;
            }
            if ch == 1 {
                out[f] = l[i];
            } else {
                out[f * ch] = l[i];
                out[f * ch + 1] = r[i];
            }
        }
        at += n;
    }
    Some(Audio {
        rate: a.rate,
        channels: a.channels,
        samples: out,
    })
}

/// The most passes of the limiter [`normalise`] makes.
const PASSES: usize = 8;

/// Bring `a` to the target loudness under the ceiling. Returns `None` when cancelled.
///
/// The gain is the target minus the measurement. If that would put a true peak over the
/// ceiling, either the limiter holds it there or, with the limiter off, the gain stops
/// where the peak meets the ceiling.
///
/// Limiting takes a little loudness away, and the limiter hears true peaks through a short
/// filter, which misses what stands at the edge of the band (up to 0.2 dB on real music,
/// round 51). So each pass is read again, its loudness and its true peak exactly: the gain
/// is corrected by what the loudness lacks, and the limiter's ceiling by what the peak
/// passes or leaves spare, until both land (within 0.05 LU and 0.02 dB; eight passes at
/// most, the best kept). What is still over at the end comes off the level.
pub fn normalise(
    a: &mut Audio,
    l: &Loudness,
    cancel: &mut dyn FnMut() -> bool,
) -> Option<Normalised> {
    let mut reader = ExactPeak::new();
    let measured = integrated(a);
    let tp = true_peak(&mut reader, a, cancel)?;
    let mut report = Normalised {
        measured_lufs: measured,
        measured_dbtp: tp,
        lufs: measured,
        dbtp: tp,
        ..Default::default()
    };
    let (Some(target), Some(m)) = (l.target_lufs, measured) else {
        return Some(report);
    };
    let hold = l.ceiling_dbtp - UNDER_DB;
    let mut gain = ((target as f64 - m) as f32).min(MAX_GAIN_DB);
    if tp + gain <= hold || !l.limit {
        gain = gain.min(hold - tp);
        scale(&mut a.samples, gain);
        report.gain_db = gain;
        report.lufs = Some(m + gain as f64);
        report.dbtp = tp + gain;
        return Some(report);
    }
    struct Pass {
        miss: f64,
        out: Audio,
        lufs: f64,
        dbtp: f32,
        gain: f32,
    }
    let mut best: Option<Pass> = None;
    let mut ceiling = l.ceiling_dbtp;
    for _ in 0..PASSES {
        let out = limited(a, gain, ceiling, cancel)?;
        let Some(lufs) = integrated(&out) else { break };
        let dbtp = true_peak(&mut reader, &out, cancel)?;
        let (err, spare) = (target as f64 - lufs, hold - dbtp);
        let miss = (err.abs() / 0.05).max(spare.abs() as f64 / 0.02);
        if best.as_ref().is_none_or(|b| miss < b.miss) {
            best = Some(Pass {
                miss,
                out,
                lufs,
                dbtp,
                gain,
            });
        }
        if miss < 1.0 || gain >= MAX_GAIN_DB {
            break;
        }
        gain = (gain + err as f32).min(MAX_GAIN_DB);
        ceiling = (ceiling + spare).min(0.0);
    }
    if let Some(b) = best {
        *a = b.out;
        let down = (hold - b.dbtp).min(0.0);
        if down < 0.0 {
            scale(&mut a.samples, down);
        }
        report.gain_db = b.gain;
        report.limited = true;
        report.lufs = Some(b.lufs + down as f64);
        report.dbtp = b.dbtp + down;
    }
    Some(report)
}

/// The last word on the true peak: `a` read as the file will hold it — `stored` its bits
/// and dither when they are integers — and turned down by what that puts over the ceiling
/// (a few thousandths of a dB for 16 bits). `report` then says what the file reads.
/// Returns `None` when cancelled.
pub fn settle(
    a: &mut Audio,
    l: &Loudness,
    stored: Option<(u16, Dither)>,
    report: &mut Normalised,
    cancel: &mut dyn FnMut() -> bool,
) -> Option<()> {
    let mut reader = ExactPeak::new();
    let asked = l.target_lufs.is_some() && report.measured_lufs.is_some();
    // Turning it down dithers it anew: twice is enough, and the third is the reading.
    for left in (0..4).rev() {
        report.dbtp = match stored {
            Some((bits, dither)) => {
                let full = (1i64 << (bits - 1)) as f32;
                let file = Audio {
                    samples: quantise(&a.samples, a.channels, bits, dither)
                        .iter()
                        .map(|v| *v as f32 / full)
                        .collect(),
                    ..*a
                };
                true_peak(&mut reader, &file, cancel)?
            }
            None => true_peak(&mut reader, a, cancel)?,
        } + SAID_DB;
        let over = report.dbtp - l.ceiling_dbtp;
        if !asked || over <= 0.0 || left == 0 {
            break;
        }
        let down = -(over + UNDER_DB);
        scale(&mut a.samples, down);
        report.lufs = report.lufs.map(|v| v + down as f64);
        if !report.limited {
            report.gain_db += down;
        }
    }
    Some(())
}

/// Samples cut to `bits`-bit integers (full scale ±2^(bits−1)), with dither: one
/// Terminus `Ditherer` per channel, seeded the same every time so an export is
/// repeatable. Digital silence stays exact zeros.
pub fn quantise(samples: &[f32], channels: u16, bits: u16, dither: Dither) -> Vec<i32> {
    let ch = channels.max(1) as usize;
    let full = (1i64 << (bits - 1)) as f32;
    let (lo, hi) = (
        -(1i64 << (bits - 1)) as i32,
        ((1i64 << (bits - 1)) - 1) as i32,
    );
    let shaping = match dither {
        Dither::Shaped => Some(Shaping::Optimized),
        Dither::Tpdf => Some(Shaping::Flat),
        Dither::Off => None,
    };
    let mut d: Vec<Ditherer> = (0..ch)
        .map(|c| {
            Ditherer::new(u64::from(
                0x9e37_79b9 ^ (c as u32).wrapping_mul(0x85eb_ca6b),
            ))
        })
        .collect();
    samples
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            let y = match shaping {
                Some(sh) => d[i % ch].process(x, bits as u32, sh),
                None => x,
            };
            ((y * full).round() as i64).clamp(lo as i64, hi as i64) as i32
        })
        .collect()
}
