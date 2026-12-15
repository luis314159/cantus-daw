//! A unit's **view**: which of its drawings its window shows (Vetus's record or cassette,
//! ADR 0130) — a user preference per unit kind, like a colourway (ADR 0127 §Colourways):
//! never in a song, never heard. `settings.json`'s `unit_views` (`{ "vetus": "cassette" }`)
//! is applied on the thread that draws by `CantusApp::apply_unit_views` — at start in
//! `CantusApp::assemble` and whenever one changes; the exported plug-in's window has no
//! settings file and keeps a choice for its session.

use std::cell::RefCell;

thread_local! {
    /// The views chosen on this thread: (unit, view id).
    static VIEWS: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    /// Counts the changes of the choices (a unit's sheet may follow its view, ADR 0190).
    static EPOCH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// A number that changes when any choice does (`skin::sheets_digest` keys on it).
pub fn epoch() -> u64 {
    EPOCH.with(|e| e.get())
}

/// A content digest of every choice (order does not matter): equal for equal choices, in
/// any run, so a picture keyed on it is right across restarts too.
pub fn digest() -> u64 {
    VIEWS.with(|v| {
        let v = v.borrow();
        let mut all: Vec<(&str, &str)> = v.iter().map(|(u, i)| (u.as_str(), i.as_str())).collect();
        all.sort_unstable();
        // FNV-1a over the bytes, separators between the parts.
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for (u, i) in all {
            for b in u.bytes().chain([0]).chain(i.bytes()).chain([1]) {
                h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
            }
        }
        h
    })
}

fn changed() {
    EPOCH.with(|e| e.set(e.get() + 1));
}

/// Every choice at once (the settings' map).
pub fn set_views<'a>(choices: impl IntoIterator<Item = (&'a str, &'a str)>) {
    VIEWS.with(|v| {
        let new: Vec<(String, String)> = choices
            .into_iter()
            .map(|(u, id)| (u.to_string(), id.to_string()))
            .collect();
        let mut v = v.borrow_mut();
        if *v != new {
            *v = new;
            changed();
        }
    });
}

/// One unit's choice.
pub fn set_view(unit: &str, id: &str) {
    VIEWS.with(|v| {
        let mut v = v.borrow_mut();
        if !v.iter().any(|(u, i)| u == unit && i == id) {
            v.retain(|(u, _)| u != unit);
            v.push((unit.to_string(), id.to_string()));
            changed();
        }
    });
}

/// The view chosen for `unit`, if any.
pub fn view_of(unit: &str) -> Option<String> {
    VIEWS.with(|v| {
        v.borrow()
            .iter()
            .find(|(u, _)| u == unit)
            .map(|(_, id)| id.clone())
    })
}

/// Whether `unit`'s chosen view is `id`, the default answering for none.
pub fn is(unit: &str, id: &str, default: &str) -> bool {
    VIEWS.with(|v| {
        let v = v.borrow();
        let chosen = v.iter().find(|(u, _)| u == unit).map(|(_, i)| i.as_str());
        chosen.unwrap_or(default) == id
    })
}

/// Round 49 (ADR 0190): the units with a face of their own, and the face each wore before,
/// which stays a choice in the unit's ⋯ menu.
pub mod face {
    /// The view id of the face a unit wore before round 49.
    pub const CLASSIC: &str = "classic";
    /// Fragor's panel: brass unless this unit's view is [`NICKEL`].
    pub const FRAGOR_PANEL: &str = "fragor.panel";
    pub const NICKEL: &str = "nickel";
    /// Fragor's In and Out ends beside the pedals: off unless this unit's view is [`ON`].
    pub const FRAGOR_ENDS: &str = "fragor.ends";
    pub const ON: &str = "on";

    /// Whether `unit` (`concentus`, `fragor`, `tympanum`) shows the face it wore before:
    /// the person chose it, or *Units wear their own faces* is off.
    pub fn classic(unit: &str) -> bool {
        !crate::kit::skin::enabled() || super::view_of(unit).as_deref() == Some(CLASSIC)
    }
}
