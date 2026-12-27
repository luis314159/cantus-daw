//! Whether what a modulation unit's telemetry says is *now* (round 51): the engine counts its
//! blocks (`tel::BLOCKS`), and a unit that rests, a paused engine or a bypassed unit leaves its
//! last reading standing. A face that drew that reading would show a movement nobody hears.

use cantus_dsp::modfx_clock::tel;

/// After this long with no new block, the reading is no longer now: five of the longest buffers
/// the settings offer (4096 samples, 93 ms at 44.1 kHz).
const STALE_S: f64 = 0.5;

/// Follows the block count from frame to frame.
#[derive(Copy, Clone, Debug, Default)]
pub struct Live {
    blocks: f32,
    moved_at: Option<f64>,
    /// A picture with no engine: this block count is now for as long as it stands.
    pinned: Option<f32>,
}

impl Live {
    /// The reading `t` at `now` (the window's clock): whether it is what the unit does now. The
    /// first count seen is only noted — it may be an old one, left by a unit at rest — so the
    /// face wakes at the second block.
    pub fn take(&mut self, t: &[f32; 64], now: f64, bypassed: bool) -> bool {
        let blocks = t[tel::BLOCKS];
        let fresh = blocks > 0.0 && self.blocks > 0.0 && blocks != self.blocks;
        self.blocks = blocks;
        if bypassed {
            self.moved_at = None;
            self.pinned = None;
            return false;
        }
        if self.pinned == Some(blocks) {
            return true;
        }
        if fresh {
            self.pinned = None;
            self.moved_at = Some(now);
        } else if self
            .moved_at
            .is_some_and(|at| !(0.0..=STALE_S).contains(&(now - at)))
        {
            self.moved_at = None;
        }
        self.moved_at.is_some()
    }

    /// Hold the reading `t` as now until a real block comes (`demo_feed`'s still picture).
    pub fn pin(&mut self, t: &[f32; 64]) {
        self.pinned = Some(t[tel::BLOCKS]);
    }

    /// Whether the window has another frame to ask for: blocks come, or came a moment ago and
    /// the picture must still be laid to rest.
    pub fn moving(&self) -> bool {
        self.moved_at.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(blocks: f32) -> [f32; 64] {
        let mut t = [0.0; 64];
        t[tel::BLOCKS] = blocks;
        t
    }

    #[test]
    fn a_reading_is_now_only_while_blocks_come() {
        let mut l = Live::default();
        assert!(!l.take(&at(0.0), 0.0, false), "no engine");
        assert!(!l.take(&at(90.0), 0.1, false), "an old reading, only noted");
        assert!(!l.take(&at(90.0), 0.2, false), "and it stands still");
        assert!(l.take(&at(91.0), 0.3, false), "a block came");
        assert!(l.take(&at(91.0), 0.7, false), "a moment ago");
        assert!(l.moving(), "one frame more is owed");
        assert!(!l.take(&at(91.0), 0.9, false), "the engine stopped");
        assert!(!l.moving(), "and the window rests");
        assert!(l.take(&at(92.0), 1.0, false));
        assert!(!l.take(&at(93.0), 1.1, true), "bypassed: at once");
        assert!(!l.moving());
        assert!(
            !l.take(&at(93.0), 1.2, false),
            "back in, the next block counts"
        );
        assert!(
            l.take(&at(2.0), 1.3, false),
            "a reset unit counts from the start"
        );
    }

    /// The longest buffer a device may ask for, on a screen that drops three frames of four.
    #[test]
    fn a_long_buffer_is_no_rest() {
        let longest = crate::settings::BUFFER_SIZES.into_iter().max().unwrap();
        let buffer = f64::from(longest) / 44_100.0;
        for frame in [1.0 / 60.0, 1.0 / 15.0] {
            let mut l = Live::default();
            let mut i = 0;
            while f64::from(i) * frame < 5.0 {
                let now = f64::from(i) * frame;
                let shown = l.take(&at(1.0 + (now / buffer).floor() as f32), now, false);
                if now > 3.0 * buffer {
                    assert!(shown && l.moving(), "{now} s, a frame of {frame} s");
                }
                i += 1;
            }
        }
    }

    #[test]
    fn a_pinned_reading_stands_until_a_real_block_and_asks_for_nothing() {
        let mut l = Live::default();
        l.pin(&at(7.0));
        assert!(l.take(&at(7.0), 0.0, false));
        assert!(l.take(&at(7.0), 60.0, false));
        assert!(!l.moving(), "a still picture");
        assert!(l.take(&at(8.0), 60.1, false), "a real block");
        assert!(l.moving());
        assert!(!l.take(&at(8.0), 61.0, false));
    }
}
