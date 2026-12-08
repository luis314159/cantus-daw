//! r47:inserts — a strip straight to the interface's outputs (ADR 0181 §7; FL's insert
//! output selector).
//!
//! A strip whose snapshot names a device output is still the master's input in the plan, so
//! it runs before the master and nothing about the graph changes. When the device the
//! processor plays has that output, the master's gather leaves the strip out and the
//! master's pass adds its sum to those channels instead, **after** the master strip (its
//! fader does not touch it) — several strips to one output sum, in snapshot order. Delay
//! compensation plans its output edge to land with what the master plays — the master's
//! arrival plus its chain's latency — and, when such a strip is the latest path, the master
//! waits for it. A device without that output (fewer channels) plays the strip on the
//! master, as before, and counts it in `EngineStats::outputs_fallen` for the interface to
//! say so. Nothing here allocates: the routes are a fixed array, read at install and
//! whenever the device's channel count changes.
//!
//! **Only the device's processor plays them** ([`Processor::prepare_device_outs`], called by
//! the backend before its callback starts). Every other processor — the offline render, the
//! export, a stem, a freeze, a range render's fork — has no interface: each strip into a
//! device output is a strip on the master there, whatever output it names, so a mixdown
//! is the same whichever pair or channel was chosen (ADR 0181 §7).
//!
//! The output callback moves the master from channels 1–2 to the main pair and copies it to
//! the cue after the processor (`routing::route`). A strip into 1–2 is always kept aside in
//! the device processor's buffer and added after that ([`Processor::add_held_outs`]): it is
//! not carried off with the master, nor copied to the cue — **the cue follows the master's
//! mix, without the strips into device outputs**, wherever the main pair is.

use super::ctx::In;
use super::*;
use cantus_core::DeviceOut;

impl Processor {
    /// The device output strip slot `slot` plays into on this device, if it has it.
    #[inline]
    pub(super) fn direct_of(&self, slot: usize) -> Option<DeviceOut> {
        if !self.plays_device() {
            return None;
        }
        self.strip_direct
            .get(slot)
            .copied()
            .flatten()
            .filter(|d| d.fits(self.out_channels))
    }

    /// Whether this is the device's processor ([`Self::prepare_device_outs`]): any other
    /// plays every strip into a device output on the master.
    #[inline]
    fn plays_device(&self) -> bool {
        !self.held_outs.is_empty()
    }

    /// Whether the master's gather leaves `input` out: a strip's output edge into a device
    /// output this device has.
    #[inline]
    pub(super) fn gathered_elsewhere(&self, input: In) -> bool {
        self.any_direct && matches!(input, In::Out(s) if self.direct_of(s as usize).is_some())
    }

    /// The routes of `snapshot`'s strips, by slot (at install, before compensating).
    pub(super) fn install_device_outs(&mut self, snapshot: &Snapshot) {
        *self.strip_direct = [None; MAX_STRIPS];
        self.any_direct = false;
        for (i, s) in snapshot.strips.iter().enumerate() {
            if let (Some(&slot), Some(d)) = (self.strip_to_slot.get(i), s.device_out) {
                self.strip_direct[slot] = Some(d);
                self.any_direct = true;
            }
        }
        self.count_fallen();
    }

    fn count_fallen(&mut self) {
        let channels = self.out_channels;
        self.stats.outputs_fallen = if self.plays_device() {
            self.strip_direct
                .iter()
                .flatten()
                .filter(|d| !d.fits(channels))
                .count() as u64
        } else {
            0
        };
    }

    /// The device's channel count for this block: when it changed, the routes are planned
    /// again (a strip into outputs the device has not falls back on the master).
    pub(super) fn note_out_channels(&mut self, channels: usize) {
        if channels == self.out_channels {
            return;
        }
        self.out_channels = channels;
        if self.any_direct {
            self.count_fallen();
            self.compensate();
            self.map_dirty = true;
        }
    }

    /// Make this the device's processor: it plays strips into device outputs on them, with
    /// room to keep those into outputs 1–2 aside past the callback's routing. Off the audio
    /// thread, before the callback starts. Allocates.
    pub fn prepare_device_outs(&mut self) {
        if self.held_outs.is_empty() {
            self.held_outs = vec![0.0; 2 * MAX_BLOCK_FRAMES];
            if self.any_direct {
                self.count_fallen();
                self.compensate();
                self.map_dirty = true;
            }
        }
    }

    /// Add what was kept aside for outputs 1–2 to the device's buffer, after the callback's
    /// routing moved the master to its pair and copied it to the cue. Allocation-free.
    pub fn add_held_outs(&mut self, data: &mut [f32], channels: usize) {
        if !self.held_used {
            return;
        }
        self.held_used = false;
        let channels = channels.max(1);
        let frames = (data.len() / channels).min(self.held_outs.len() / 2);
        for i in 0..frames {
            for c in 0..channels.min(2) {
                let v = std::mem::take(&mut self.held_outs[i * 2 + c]);
                data[i * channels + c] += v;
            }
        }
    }

    /// The pass's strips into device outputs, added to `out` (the pass's stretch of the
    /// device's buffer, starting at frame `p0` of the block) at their channels.
    pub(super) fn add_device_outs(
        &mut self,
        out: &mut [f32],
        channels: usize,
        p0: usize,
        n: usize,
    ) {
        if !self.any_direct {
            return;
        }
        let nodes = self.nodes.clone();
        for oi in 0..self.strip_play_order.len() {
            let slot = self.strip_play_order[oi];
            let Some(d) = self.direct_of(slot) else {
                continue;
            };
            let Some(o) = nodes.read(&nodes.strips[slot].out) else {
                continue;
            };
            let o: &strip::StripOut = &o;
            if !o.ran {
                continue;
            }
            let first = usize::from(d.first);
            for i in 0..n.min(o.out_l.len()) {
                let (l, r) = (o.out_l[i], o.out_r[i]);
                let pair = [l, r];
                let mid = [(l + r) * 0.5];
                let vals: &[f32] = if d.stereo { &pair } else { &mid };
                for (c, v) in vals.iter().enumerate() {
                    let ch = first + c;
                    if ch < 2 {
                        self.held_outs[(p0 + i) * 2 + ch] += *v;
                        self.held_used = true;
                    } else if ch < channels {
                        out[i * channels + ch] += *v;
                    }
                }
            }
        }
    }
}
