//! The channel names of the interface in use, where every input menu can read them
//! (round 20): "Guitar" instead of "In 3" in a track's header, the inspector, the mixer.
//!
//! The UI is drawn on one thread; the table is that thread's, refreshed by
//! `audio_setup::tick` when the interface or its names change.

use std::cell::RefCell;

thread_local! {
    static INPUTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// r47:inserts — the outputs' names, for the strips' output menus (ADR 0181 §7).
    static OUTPUTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// r47:inserts — replace the outputs' table, as [`set_inputs`] the inputs'.
pub fn set_outputs(names: &[String]) {
    OUTPUTS.with(|n| {
        let mut n = n.borrow_mut();
        if n.as_slice() != names {
            n.clear();
            n.extend(names.iter().cloned());
        }
    });
}

/// r47:inserts — write output channel `first` (and `first + 1`) by name, as
/// [`write_input`] writes an input.
pub fn write_output(first: usize, stereo: bool, b: &mut String) -> bool {
    OUTPUTS.with(|n| write_named(&n.borrow(), first, stereo, b))
}

/// Replace the table (the interface in use, or none).
pub fn set_inputs(names: &[String]) {
    INPUTS.with(|n| {
        let mut n = n.borrow_mut();
        if n.as_slice() != names {
            n.clear();
            n.extend(names.iter().cloned());
        }
    });
}

/// r47:inserts — the names the menus read (ADR 0181): the user's own from *Channels &
/// routing…* where set, else the interface's own as its driver gives them (ASIO's channel
/// names), else none — never an invented one ("In n" is the menus' own word).
pub fn merged(user: &[String], driver: &[String]) -> Vec<String> {
    let n = user.len().max(driver.len());
    (0..n)
        .map(|i| {
            let own = user.get(i).map(|s| s.trim()).filter(|s| !s.is_empty());
            let drv = driver.get(i).map(|s| s.trim()).filter(|s| !s.is_empty());
            own.or(drv).unwrap_or_default().to_string()
        })
        .collect()
}

/// Write input channel `first` (and `first + 1` for a pair) by name into `b`, when named.
/// A pair whose two channels are named alike ("Keys L", "Keys R") or only one is named
/// shows that name; two different names show both ("Mic / Guitar"). Returns whether it
/// wrote anything.
pub fn write_input(first: usize, stereo: bool, b: &mut String) -> bool {
    INPUTS.with(|n| write_named(&n.borrow(), first, stereo, b))
}

fn write_named(n: &[String], first: usize, stereo: bool, b: &mut String) -> bool {
    {
        let get = |c: usize| n.get(c).map(|s| s.trim()).filter(|s| !s.is_empty());
        match (get(first), stereo.then(|| get(first + 1)).flatten()) {
            (Some(a), None) => {
                b.push_str(a);
                true
            }
            (None, Some(c)) => {
                b.push_str(c);
                true
            }
            (Some(a), Some(c)) => {
                let stem = |s: &str| {
                    let mut x = s.to_string();
                    for suffix in [" Left", " Right", " L", " R", " left", " right"] {
                        if let Some(t) = s.strip_suffix(suffix) {
                            x = t.trim_end().to_string();
                            break;
                        }
                    }
                    x
                };
                if a == c || (!stem(a).is_empty() && stem(a) == stem(c)) {
                    b.push_str(&stem(a));
                } else {
                    b.push_str(a);
                    b.push_str(" / ");
                    b.push_str(c);
                }
                true
            }
            (None, None) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// r47:inserts — the user's own name wins, the driver's fills the rest, none is invented.
    #[test]
    fn the_users_name_wins_and_the_drivers_fills_the_rest() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let user = s(&["Vocal", "", "  "]);
        let driver = s(&["Analog In 1", "Analog In 2", "", "Hi-Z 4"]);
        assert_eq!(
            merged(&user, &driver),
            s(&["Vocal", "Analog In 2", "", "Hi-Z 4"])
        );
        assert_eq!(merged(&[], &[]), Vec::<String>::new());
        assert_eq!(merged(&user, &[]), s(&["Vocal", "", ""]));
    }
}
