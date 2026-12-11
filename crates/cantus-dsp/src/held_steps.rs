//! r48:motor (ADR 0188) — the pan and the fine pitch of the notes **held** on a one-voice
//! instrument: when the note on top is let go, the voice goes back to one of them, at that
//! note's own again. A fixed table, no allocation; a note with neither is not kept.

use crate::voices::NOTE_STACK;

/// One note's: its id, its pan (−1…1) and its fine pitch in semitones.
pub type Held = (u64, f32, f32);

#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct HeldSteps {
    notes: [Held; NOTE_STACK],
    len: usize,
}

impl HeldSteps {
    /// Note `id` starts with this pan and pitch. Over a full table the oldest goes, as it
    /// does from the voice's own stack of held notes.
    pub fn hold(&mut self, id: u64, pan: f32, fine: f32) {
        self.let_go(id);
        if pan == 0.0 && fine == 0.0 {
            return;
        }
        if self.len == NOTE_STACK {
            self.notes.copy_within(1.., 0);
            self.len -= 1;
        }
        self.notes[self.len] = (id, pan, fine);
        self.len += 1;
    }

    /// Note `id` is let go.
    pub fn let_go(&mut self, id: u64) {
        if let Some(i) = self.held().iter().position(|n| n.0 == id) {
            self.notes.copy_within(i + 1..self.len, i);
            self.len -= 1;
        }
    }

    /// Note `id`'s pitch is moved (a bend drawn by hand over its own): where it is now.
    pub fn bend(&mut self, id: u64, fine: f32) {
        let len = self.len;
        if let Some(n) = self.notes[..len].iter_mut().find(|n| n.0 == id) {
            n.2 = fine;
        }
    }

    /// Note `id`'s pan and pitch; none for one that has neither.
    pub fn of(&self, id: u64) -> (f32, f32) {
        let n = self.held().iter().find(|n| n.0 == id);
        n.map_or((0.0, 0.0), |n| (n.1, n.2))
    }

    /// The notes held, oldest first.
    pub fn held(&self) -> &[Held] {
        &self.notes[..self.len]
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_what_is_held_and_nothing_else() {
        let mut h = HeldSteps::default();
        h.hold(1, 0.0, 0.0);
        assert!(h.held().is_empty());
        h.hold(1, -1.0, 0.25);
        h.hold(2, 0.5, 0.0);
        h.bend(2, 1.5);
        h.bend(9, 1.0);
        assert_eq!(h.held(), [(1, -1.0, 0.25), (2, 0.5, 1.5)]);
        h.let_go(1);
        assert_eq!((h.of(1), h.of(2)), ((0.0, 0.0), (0.5, 1.5)));
        h.hold(2, 0.0, 0.0);
        assert!(h.held().is_empty(), "played again with neither");
        for id in 0..40 {
            h.hold(id, 1.0, 0.0);
        }
        assert_eq!(h.held().len(), NOTE_STACK);
        assert_eq!(h.held()[0].0, 40 - NOTE_STACK as u64);
        h.clear();
        assert!(h.held().is_empty());
    }
}
