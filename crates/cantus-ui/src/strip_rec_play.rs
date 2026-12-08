//! r47:recorder — hearing a take on the recorder's face: *Play* (the take, or the selection
//! of it) and *Loop* (the same, round and round), through the one audition voice
//! (`crate::audition_voice`, `Voice::Recorder`), at the take's gain.
//!
//! The engine's audition plays a sample once; a loop is laid as the selection repeated end
//! to end in one sample (seamless: frame after frame, no gap at the seam), played again
//! when it has run out.

use crate::app::CantusApp;
use crate::audition_voice::Voice;
use cantus_core::{EffectId, SampleData, StripId};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A loop is laid at least this long before it is played again.
const LOOP_LAID_S: f64 = 30.0;
/// … and never more than this many times round.
const LOOP_MOST: usize = 64;

/// What the face is playing.
#[derive(Clone, Debug)]
pub struct Playing {
    pub effect: EffectId,
    pub take: u32,
    /// The file's frames heard, `[from, to)`.
    pub from: u64,
    pub to: u64,
    pub looped: bool,
    pub rate: u32,
    started: Instant,
    /// How long the sample sent lasts.
    lasts: Duration,
    sample: Arc<SampleData>,
}

impl Playing {
    /// The file's frame heard now (for the face's playhead).
    pub fn frame_now(&self) -> u64 {
        let len = self.to.saturating_sub(self.from).max(1);
        let t = self.started.elapsed().as_secs_f64();
        let n = (t * f64::from(self.rate)) as u64;
        if self.looped {
            self.from + n % len
        } else {
            (self.from + n).min(self.to)
        }
    }
}

/// Play frames `[from, to)` of a take (`looped`: round and round). `false` when its file
/// could not be read.
pub fn play(
    app: &mut CantusApp,
    strip: StripId,
    effect: EffectId,
    take: u32,
    span: (u64, u64),
    looped: bool,
) -> bool {
    let Some(t) = super::takes(app, strip, effect).take(take).cloned() else {
        return false;
    };
    let Some(src) = app.project().audio_source(t.source).cloned() else {
        return false;
    };
    let path = app.audio_file(&src);
    let data = match app
        .engine
        .samples
        .load_audio(&path.to_string_lossy(), src.sample_rate)
    {
        Ok(d) => d,
        Err(e) => {
            app.strip_rec.error = Some(e);
            return false;
        }
    };
    let ch = usize::from(data.channels.clamp(1, 2));
    let frames = data.frames.len() / ch;
    let (a, b) = ((span.0 as usize).min(frames), (span.1 as usize).min(frames));
    if b <= a {
        return false;
    }
    let gain = cantus_dsp::math::powf(10.0, t.gain_db / 20.0);
    let one = &data.frames[a * ch..b * ch];
    let rounds = if looped {
        let len_s = (b - a) as f64 / f64::from(src.sample_rate.max(1));
        ((LOOP_LAID_S / len_s).ceil() as usize).clamp(1, LOOP_MOST)
    } else {
        1
    };
    let mut out = Vec::with_capacity(one.len() * rounds);
    for _ in 0..rounds {
        out.extend(one.iter().map(|x| x * gain));
    }
    let lasts =
        Duration::from_secs_f64((out.len() / ch) as f64 / f64::from(src.sample_rate.max(1)));
    let sample = Arc::new(SampleData {
        rate: src.sample_rate,
        channels: ch as u8,
        frames: out.into(),
        stream: None,
    });
    app.take_audition_voice(Voice::Recorder);
    app.engine.preview(Some((sample.clone(), 1.0)));
    app.strip_rec.play = Some(Playing {
        effect,
        take,
        from: a as u64,
        to: b as u64,
        looped,
        rate: src.sample_rate.max(1),
        started: Instant::now(),
        lasts,
        sample,
    });
    true
}

/// Stop what the face plays.
pub fn stop(app: &mut CantusApp) {
    if app.strip_rec.play.take().is_some() {
        app.release_audition_voice(Voice::Recorder);
    }
}

/// Once a frame: a loop that ran out is played again; a take played once is over.
pub fn tick(app: &mut CantusApp) {
    let Some(p) = app.strip_rec.play.as_ref() else {
        return;
    };
    if p.started.elapsed() < p.lasts {
        return;
    }
    if !p.looped {
        app.strip_rec.play = None;
        app.drop_audition_voice(Voice::Recorder);
        return;
    }
    let sample = p.sample.clone();
    app.engine.preview(Some((sample, 1.0)));
    if let Some(p) = app.strip_rec.play.as_mut() {
        p.started = Instant::now();
    }
}
