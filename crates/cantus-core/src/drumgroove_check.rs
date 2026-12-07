//! The groove library's validator (ADR 0178): every groove parses, a drummer with two
//! hands and two feet can play it at the top of its tempo range, a fill ends on the bar,
//! its metadata is complete, every style has the grooves a song needs, and every built-in
//! file carries its CC0 line. The library's test runs it on everything; `tools/grooves/
//! check.sh` runs that test.

use crate::drumgroove::{DrumGroove, FillLength, Limb, Role, SectionKind};
use crate::drumgroove_lib::{parse_builtin, StyleDef};
use crate::drumgroove_text::GrooveFile;
use crate::time::{Ticks, PPQ};

/// The shortest gap between two strokes of one hand, ms (about 20 a second: a single
/// hand's fastest strokes, with the fingers).
pub const HAND_MS: f64 = 48.0;
/// The shortest gap between two strokes of one foot, ms (heel-toe doubles).
pub const FOOT_MS: f64 = 80.0;
/// Two hits closer than this on one piece are a doubled stroke, ms.
pub const SAME_PIECE_MS: f64 = 12.0;

/// Ms a tick lasts at a tempo.
fn tick_ms(bpm: f64) -> f64 {
    60_000.0 / (bpm * PPQ as f64)
}

/// The latest time each limb struck, ms (`-inf` before its first stroke).
type State = [f64; 4];

fn limb_index(l: Limb) -> usize {
    match l {
        Limb::LeftHand => 0,
        Limb::RightHand => 1,
        Limb::LeftFoot => 2,
        Limb::RightFoot => 3,
    }
}

fn min_gap(l: Limb) -> f64 {
    match l {
        Limb::LeftHand | Limb::RightHand => HAND_MS,
        _ => FOOT_MS,
    }
}

/// Whether two hands and two feet can play these strokes (time in ms, role), in order.
/// A search over every way to give each stroke a limb, keeping only the assignments no
/// other beats (each limb free at least as early).
pub fn limbs_can_play(strokes: &[(f64, Role)], double_kick: bool) -> Result<(), String> {
    const FREE: f64 = f64::NEG_INFINITY;
    let mut states: Vec<State> = vec![[FREE; 4]];
    for (i, (t, role)) in strokes.iter().enumerate() {
        let mut next: Vec<State> = Vec::new();
        for s in &states {
            if role.is_two_handed() {
                if t - s[0] >= HAND_MS && t - s[1] >= HAND_MS {
                    let mut n = *s;
                    n[0] = *t;
                    n[1] = *t;
                    next.push(n);
                }
                continue;
            }
            for l in role.limbs(double_kick) {
                let k = limb_index(*l);
                if t - s[k] >= min_gap(*l) {
                    let mut n = *s;
                    n[k] = *t;
                    next.push(n);
                }
            }
        }
        // Keep the states no other dominates (every limb free no later).
        next.sort_by(|a, b| a.iter().sum::<f64>().total_cmp(&b.iter().sum::<f64>()));
        let mut kept: Vec<State> = Vec::new();
        for n in next {
            if !kept.iter().any(|k| (0..4).all(|j| k[j] <= n[j])) {
                kept.push(n);
            }
            if kept.len() >= 64 {
                break;
            }
        }
        if kept.is_empty() {
            return Err(format!(
                "stroke {} ({role} at {t:.0} ms) needs a fifth limb or a faster one",
                i + 1
            ));
        }
        states = kept;
    }
    Ok(())
}

/// Check one groove on its own (not its style's completeness).
pub fn check_groove(g: &DrumGroove) -> Vec<String> {
    let mut out = Vec::new();
    let mut say = |m: String| out.push(format!("{}: {m}", g.id));
    let m = &g.meta;
    if g.name.trim().is_empty() {
        say("no name".into());
    }
    if m.style.trim().is_empty() {
        say("no style".into());
    }
    if !(1..=5).contains(&m.intensity) {
        say(format!("intensity {} is not 1 … 5", m.intensity));
    }
    if m.tags.is_empty() {
        say("no tags".into());
    }
    if m.tempo.min < 30 || m.tempo.max > 300 || m.tempo.max < m.tempo.min + 10 {
        say(format!(
            "tempo {}-{} is not a range a style is played in",
            m.tempo.min, m.tempo.max
        ));
    }
    if g.hits.is_empty() {
        say("no hits".into());
        return out;
    }
    let bar = g.bar().0;
    if g.is_fill() {
        match g.fill_length() {
            None => say(format!(
                "a fill of {} ticks is not a beat, a half, a bar or two",
                g.length.0
            )),
            Some(l) => {
                let pulse = crate::drumgroove::pulse(m.meter).0;
                let last = g.hits.iter().map(|h| h.at.0).max().unwrap_or(0);
                if last < g.length.0 - pulse {
                    say(format!(
                        "the fill ({}) stops before its last pulse: it must lead into the bar",
                        l.id()
                    ));
                }
            }
        }
    } else if g.length.0 % bar != 0 || g.length.0 == 0 {
        say(format!("{} ticks is not whole bars", g.length.0));
    }
    for h in &g.hits {
        if h.at.0 < 0 || h.time().0 >= g.length.0 {
            say(format!(
                "{} at {} sounds outside the groove",
                h.role, h.at.0
            ));
        }
        if h.time().0 < -(PPQ / 8) {
            say(format!(
                "{} at {} is played more than a 32nd early",
                h.role, h.at.0
            ));
        }
    }
    // Doubled strokes on one piece (two hats at once, one role twice).
    let ms = tick_ms(m.tempo.max as f64);
    for (i, a) in g.hits.iter().enumerate() {
        for b in g.hits[i + 1..].iter() {
            let dt = (b.time().0 - a.time().0) as f64 * ms;
            if dt > SAME_PIECE_MS {
                break;
            }
            let hat = |r: Role| matches!(r, Role::HatClosed | Role::HatHalf | Role::HatOpen);
            if a.role == b.role || (hat(a.role) && hat(b.role)) {
                say(format!(
                    "{} and {} at once (tick {})",
                    a.role, b.role, a.at.0
                ));
            }
        }
    }
    // Four limbs, at the fastest tempo: a groove looped twice; a fill and the crash and
    // kick it lands on.
    let mut strokes: Vec<(f64, Role)> = Vec::new();
    let reps = if g.is_fill() { 1 } else { 2 };
    for r in 0..reps {
        for h in &g.hits {
            strokes.push(((h.time().0 + r * g.length.0) as f64 * ms, h.role));
        }
    }
    if g.is_fill() {
        strokes.push((g.length.0 as f64 * ms, Role::Crash));
        strokes.push((g.length.0 as f64 * ms, Role::Kick));
    }
    strokes.sort_by(|a, b| a.0.total_cmp(&b.0));
    if let Err(e) = limbs_can_play(&strokes, g.double_kick()) {
        say(format!("not playable at {} BPM: {e}", m.tempo.max));
    }
    out
}

/// Check a style's file: CC0, the style, one metre, every groove, and the set a song
/// needs — an intro, two verses, a chorus, a bridge, an ending, and at least four fills
/// covering a beat, a half bar, a bar and two bars.
pub fn check_style(def: &StyleDef, file: &GrooveFile) -> Vec<String> {
    let mut out = Vec::new();
    if !file.cc0 {
        out.push(format!("{}: no CC0 line in its header", def.file));
    }
    let Some(first) = file.grooves.first() else {
        out.push(format!("{}: no grooves", def.file));
        return out;
    };
    let meter = first.meta.meter;
    for g in &file.grooves {
        if g.meta.style != def.id {
            out.push(format!(
                "{}: style {:?} in {}'s file",
                g.id, g.meta.style, def.id
            ));
        }
        if g.meta.meter != meter {
            out.push(format!("{}: {} in a {} style", g.id, g.meta.meter, meter));
        }
        out.extend(check_groove(g));
    }
    let count = |k: SectionKind| file.grooves.iter().filter(|g| g.meta.kind == k).count();
    for (k, n) in [
        (SectionKind::Intro, 1),
        (SectionKind::Verse, 2),
        (SectionKind::Chorus, 1),
        (SectionKind::Bridge, 1),
        (SectionKind::Ending, 1),
        (SectionKind::Fill, 4),
    ] {
        if count(k) < n {
            out.push(format!(
                "{}: {} {} grooves, at least {n} wanted",
                def.id,
                count(k),
                k.id()
            ));
        }
    }
    for l in FillLength::ALL {
        let t: Ticks = l.ticks(meter);
        if !file.grooves.iter().any(|g| g.is_fill() && g.length == t) {
            out.push(format!("{}: no fill of {}", def.id, l.id()));
        }
    }
    out
}

/// Check the whole built-in library: every file parses and passes [`check_style`].
pub fn check_builtin() -> Vec<String> {
    let mut out = Vec::new();
    for (def, parsed) in parse_builtin() {
        match parsed {
            Err(e) => out.push(format!("{}: {e}", def.file)),
            Ok(f) => out.extend(check_style(&def, &f)),
        }
    }
    out
}
