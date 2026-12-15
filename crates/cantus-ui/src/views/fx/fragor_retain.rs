//! Fragor's static bodies, tessellated once (round 49, ADR 0190): the head's covering, its
//! brushed plates, the wings' cloth, the rug. [`retained`] paints what `draw` paints the
//! first time a key is met and replays that geometry after (`Brush::retain`/`replay`), so a
//! repaint while a signal flows copies vertices instead of building ~1 500 lines and
//! diamonds again. What `draw` paints must be geometry only — no text — and depend on
//! nothing but the key.

use crate::kit::brush::Retained;
use crate::kit::Brush;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;

/// More bodies than a window ever has (a head, its ends, a few sizes dragged through);
/// past it the store starts over rather than grow without end.
const MOST: usize = 96;

thread_local! {
    static STORE: RefCell<HashMap<u64, Retained>> = RefCell::new(HashMap::new());
}

/// `draw`'s geometry, from the store when `key` is known. The key must say everything the
/// drawing depends on; the scale, the atlas and the brush's pixel density are added here.
pub(super) fn retained(b: &mut Brush, key: impl Hash, draw: impl FnOnce(&mut Brush)) {
    let atlas = b.with_cache(|_, c| (c.stats.atlas_resets, c.stats.atlas_grown));
    let id = crate::kit::cache::key((key, b.ppp().to_bits(), atlas));
    let hit = STORE.with(|s| {
        let s = s.borrow();
        s.get(&id).map(|r| b.replay(r)).is_some()
    });
    if hit {
        return;
    }
    let from = b.mark();
    draw(b);
    let kept = b.retain(from);
    STORE.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() >= MOST {
            s.clear();
        }
        s.insert(id, kept);
    });
}
