//! A value typed into a control that knows only how to *write* its readout (round 43,
//! `polish`; the second sweep's first usability finding: an exact value could be typed only
//! into Cantus's own effects, never into an instrument's knob).
//!
//! The kit's [`super::widgets::Param`] is given a formatter (`35 %`, `1.40 kHz`, `+2.5 dB`),
//! not a parser. So a typed number is mapped back through the formatter itself: the value is
//! the one whose readout reads as the number typed, found by bisection over the control's
//! travel (every readout in Cantus grows with its knob, or falls with it, never both). The
//! number is read by [`cantus_core::fx::readout::parse_readout`], so units may be typed or
//! left out, `1.2k` and `1.2 kHz` read as 1 200 Hz, and seconds typed into milliseconds (or
//! the other way round) are converted.

use crate::widgets::knob::{value_at, Taper};
use cantus_core::fx::readout::parse_readout;

/// The unit a readout is written in: what follows its number (`35 %` → `%`, `1.40 kHz` →
/// `kHz`, `+2.5 dB` → `dB`); empty for a bare number.
pub fn unit_of(readout: &str) -> &str {
    let t = readout.trim();
    let end = t
        .char_indices()
        .find(|(_, c)| {
            !(c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | '+' | '\u{2212}' | ' '))
        })
        .map_or(t.len(), |(i, _)| i);
    t[end..].trim()
}

/// The number a readout shows, in its unit's base (a kHz readout in Hz).
fn reading(readout: &str) -> Option<f32> {
    parse_readout(readout, &unit_of(readout).to_lowercase())
}

/// The value between `min` and `max` (on `taper`) whose readout, as `format` writes it, reads
/// as `n` — the number typed, in the readout's base unit. Past either end, that end. In the
/// middle of the values that all read as `n` (a readout rounds), so typing what is shown
/// changes nothing a user can see. `None` where the readout is no number (a pan's `C`).
pub fn value_for(
    n: f32,
    format: &dyn Fn(f32, &mut String),
    min: f32,
    max: f32,
    taper: Taper,
) -> Option<f32> {
    if !n.is_finite() {
        return None;
    }
    let at = |p: f32| value_at(p.clamp(0.0, 1.0), min, max, taper);
    let read = |p: f32| -> Option<f32> {
        let mut b = String::new();
        format(at(p), &mut b);
        reading(&b)
    };
    // The ends, a hair inside where an end writes a word ("Off", "∞").
    let lo = read(0.0).or_else(|| read(1e-3))?;
    let hi = read(1.0).or_else(|| read(1.0 - 1e-3))?;
    if (hi - lo).abs() <= f32::EPSILON {
        return None;
    }
    let up = hi > lo;
    // The reading as a number that grows along the travel.
    let r = |p: f32| read(p).map(|d| if up { d } else { -d });
    let target = if up { n } else { -n };
    let (first, last) = if up { (lo, hi) } else { (-lo, -hi) };
    if target <= first {
        return Some(at(0.0));
    }
    if target >= last {
        return Some(at(1.0));
    }
    // The first place along the travel where the reading passes `pred`.
    let first_where = |pred: &dyn Fn(f32) -> bool| {
        let (mut a, mut b) = (0.0f32, 1.0f32);
        for _ in 0..40 {
            let m = 0.5 * (a + b);
            if r(m).is_some_and(pred) {
                b = m;
            } else {
                a = m;
            }
        }
        b
    };
    let reached = first_where(&|d| d >= target);
    let passed = first_where(&|d| d > target);
    let shown =
        r(reached).is_some_and(|d| (d - target).abs() <= f32::EPSILON * target.abs().max(1.0));
    Some(if shown {
        at(0.5 * (reached + passed))
    } else {
        at(reached)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    fn percent(v: f32, b: &mut String) {
        let _ = write!(b, "{:.0} %", v * 100.0);
    }

    fn hertz(v: f32, b: &mut String) {
        if v >= 1000.0 {
            let _ = write!(b, "{:.2} kHz", v / 1000.0);
        } else {
            let _ = write!(b, "{v:.0} Hz");
        }
    }

    fn decibels(v: f32, b: &mut String) {
        let _ = write!(b, "{v:+.1} dB");
    }

    fn millis(v: f32, b: &mut String) {
        let _ = write!(b, "{v:.1} ms");
    }

    #[test]
    fn a_readouts_unit_is_what_follows_its_number() {
        assert_eq!(unit_of("35 %"), "%");
        assert_eq!(unit_of("1.40 kHz"), "kHz");
        assert_eq!(unit_of("+2.5 dB"), "dB");
        assert_eq!(unit_of("\u{2212}6.0 dB"), "dB");
        assert_eq!(unit_of("0.71"), "");
    }

    #[test]
    fn a_number_typed_lands_where_the_readout_reads_it() {
        let near = |a: Option<f32>, b: f32, tol: f32| {
            let a = a.expect("a value");
            assert!((a - b).abs() <= tol, "{a} for {b}");
        };
        // A percentage, read as the field reads it (a `%` readout's number is a share):
        // the unit may be typed or not.
        let pct = |t: &str| parse_readout(t, "%").unwrap();
        near(
            value_for(pct("35"), &percent, 0.0, 1.0, Taper::Linear),
            0.35,
            0.002,
        );
        near(
            value_for(pct("35 %"), &percent, 0.0, 1.0, Taper::Linear),
            0.35,
            0.002,
        );
        // Past the end: the end.
        near(
            value_for(pct("140"), &percent, 0.0, 1.0, Taper::Linear),
            1.0,
            1e-6,
        );
        near(
            value_for(pct("-5"), &percent, 0.0, 1.0, Taper::Linear),
            0.0,
            1e-6,
        );
        // A logarithmic frequency, typed in kHz or Hz.
        let k = parse_readout("1.2k", "hz").unwrap();
        near(
            value_for(k, &hertz, 20.0, 20_000.0, Taper::Log),
            1200.0,
            6.0,
        );
        near(
            value_for(440.0, &hertz, 20.0, 20_000.0, Taper::Log),
            440.0,
            0.6,
        );
        // Decibels, with the typographer's minus.
        let db = parse_readout("\u{2212}6", "db").unwrap();
        near(
            value_for(db, &decibels, -60.0, 6.0, Taper::Linear),
            -6.0,
            0.05,
        );
        // Seconds typed into milliseconds.
        let s = parse_readout("0.25 s", "ms").unwrap();
        near(
            value_for(s, &millis, 0.0, 1000.0, Taper::Linear),
            250.0,
            0.06,
        );
    }

    #[test]
    fn a_readout_that_is_no_number_takes_no_typing() {
        let word = |_: f32, b: &mut String| b.push_str("Centre");
        assert_eq!(value_for(3.0, &word, 0.0, 1.0, Taper::Linear), None);
    }
}
