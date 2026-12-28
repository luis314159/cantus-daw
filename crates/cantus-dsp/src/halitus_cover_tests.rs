//! Round 29: Halitus's coverage map. G8 reads twelve notes (alto 56 61 66 68 73 78, tenor 46
//! 50 55 60 65 70) at five dynamics; the oboe's model never sounded two notes nobody had asked
//! for. Here every semitone of both ranges sounds its note: at the five marks, halfway between
//! them, with the jaw's vibrato, through a swell from p to ff on one note, a bend of a semitone
//! either way, and slurs of a semitone, a fifth and an octave across the register break (and
//! across the top notes' change of bore), on the instrument as a user plays it (`Halitus`).
//!
//! Per 10 ms frame the note is read by the normalised autocorrelation: on its period (within 50
//! cents) and not on half of it (the octave above: the odd partials gone, odd/even under −15
//! dB), or quiet (40 dB under the render's loudest frame), or off. A note must settle (50 ms in
//! a row on it) within `SETTLE_MS` of its start, never sound the octave either way for more than
//! `WRONG_MS` before that, and once settled never leave it for more than `FALL_MS`.
//!
//! The normal suite reads one seed, the marks and the in-between dynamics at every note, the
//! gestures and the slurs where a register or a bore changes. `CANTUS_HALITUS_COVER=full` reads
//! every case at every note on eight seeds; `CANTUS_HALITUS_COVER_DUMP=<file>` writes one line
//! per case.

use super::*;

const RATE: f32 = 48_000.0;
const HOP: usize = 480;
const SETTLE_MS: usize = 300;
const WRONG_MS: usize = 40;
const FALL_MS: usize = 30;

fn full() -> bool {
    std::env::var("CANTUS_HALITUS_COVER").is_ok_and(|v| v == "full")
}

fn hz(midi: f64) -> f64 {
    440.0 * crate::math::exp2((midi - 69.0) / 12.0)
}

fn velocity_at(d: f64) -> f32 {
    const AT: [f64; 5] = [32.0, 48.0, 64.0, 88.0, 112.0];
    let i = (d.floor() as usize).min(3);
    ((AT[i] + (d - i as f64) * (AT[i + 1] - AT[i])) / 127.0) as f32
}

/// The notes beside a change: the register break (the octave key's first note) and the top
/// notes' scaled bore, two either side.
fn near_change(inst: Instrument, midi: u8) -> bool {
    let (brk, top) = match inst {
        Instrument::Alto => (65, 78),
        Instrument::Tenor => (60, 73),
    };
    (brk - 2..brk + 2).contains(&midi) || midi + 3 >= top
}

fn nacf(x: &[f32], at: usize, n: usize, lag: f64) -> f64 {
    let li = lag.floor() as usize;
    let fr = lag - li as f64;
    let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
    for i in at..at + n {
        let a = x[i] as f64;
        let b = x[i + li] as f64 * (1.0 - fr) + x[i + li + 1] as f64 * fr;
        xy += a * b;
        xx += a * a;
        yy += b * b;
    }
    xy / (xx * yy).sqrt().max(1e-30)
}

#[derive(Copy, Clone, PartialEq, Debug)]
enum Kind {
    Quiet,
    Note,
    Up,
    Down,
    Off,
}

/// The octave above, read as the analysis map reads it (`cover29.py`, YIN's first dip under 0.2):
/// the waveform as alike over half its period as this. Measured against the map on DSP 52's renders,
/// its octave-up frames read 0.79-0.85 here and its on-note frames at most 0.80 (alto 77 between mf
/// and f, which goes up the octave for 60-440 ms on every seed; round 29's 0.94 never saw it).
const HALF_UP: f64 = 0.8;
/// The octave above by ear: on its period, but its odd partials (1, 3, 5, 7) this far under its
/// even ones (2, 4, 6, 8). The map's reading (`cover29.py`): alto 77 between mf and f keeps its
/// period yet goes up the octave for 60-440 ms, which the waveform's half period never showed.
const ODD_EVEN_DB: f64 = -15.0;
/// The map's spectral frame: 50 ms under a Hann window from the frame's start.
const OE_WIN: usize = 2400;

/// Odd partials over even ones (dB) in the frame from `at`, each partial's power the largest of
/// three Goertzel readings across ±2 % of k·f.
fn odd_even_db(x: &[f32], at: usize, f: f64, hann: &[f64]) -> f64 {
    if at + OE_WIN > x.len() {
        return 0.0;
    }
    let (mut odd, mut even) = (0.0f64, 0.0f64);
    for h in 1..=8 {
        let mut best = 0.0f64;
        for d in [-0.02, 0.0, 0.02] {
            let w = 2.0 * std::f64::consts::PI * h as f64 * f * (1.0 + d) / RATE as f64;
            let c = 2.0 * crate::math::cos(w);
            let (mut s1, mut s2) = (0.0f64, 0.0f64);
            for (i, h) in hann.iter().enumerate() {
                let s0 = x[at + i] as f64 * h + c * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            best = best.max(s1 * s1 + s2 * s2 - c * s1 * s2);
        }
        if h % 2 == 1 {
            odd += best;
        } else {
            even += best;
        }
    }
    10.0 * crate::math::log10((odd + 1e-30) / (even + 1e-30))
}

/// Each frame's reading, the note's frequency at frame `k` given by `f_at`.
fn frames(x: &[f32], f_at: &dyn Fn(usize) -> f64) -> Vec<Kind> {
    let sr = RATE as f64;
    let n_fr = x.len() / HOP;
    let mut lev = vec![0.0f64; n_fr];
    for (k, l) in lev.iter_mut().enumerate() {
        let s = &x[k * HOP..(k + 1) * HOP];
        *l = s.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / HOP as f64;
    }
    let top = lev.iter().cloned().fold(0.0, f64::max);
    let hann: Vec<f64> = (0..OE_WIN)
        .map(|i| {
            0.5 - 0.5 * crate::math::cos(2.0 * std::f64::consts::PI * i as f64 / OE_WIN as f64)
        })
        .collect();
    let mut out = Vec::with_capacity(n_fr);
    for (k, &lk) in lev.iter().enumerate() {
        let t = sr / f_at(k);
        let n = (2.0 * t).max(960.0) as usize;
        let need = k * HOP + n + (2.0 * t) as usize + 2;
        if lk < top * 1e-4 || lk < 1e-12 {
            out.push(Kind::Quiet);
            continue;
        }
        if need >= x.len() {
            out.push(Kind::Quiet);
            continue;
        }
        let at = k * HOP;
        let (lo, hi) = (t * 0.9715, t * 1.0293); // ±50 cents
        let mut best = -2.0f64;
        let mut lag = lo.floor();
        while lag <= hi.ceil() {
            best = best.max(nacf(x, at, n, lag));
            lag += 1.0;
        }
        let half = nacf(x, at, n, t * 0.5);
        let kind = if best > 0.8
            && (half > HALF_UP || odd_even_db(x, at, f_at(k), &hann) <= ODD_EVEN_DB)
        {
            Kind::Up
        } else if best > 0.8 {
            Kind::Note
        } else if nacf(x, at, n, 2.0 * t) > 0.8 {
            Kind::Down
        } else {
            Kind::Off
        };
        out.push(kind);
    }
    out
}

#[derive(Debug)]
struct Reading {
    settle_ms: Option<usize>,
    wrong_ms: usize,
    crack_ms: usize,
    fall_ms: usize,
}

/// The reading of frames `a..b` (a note's span).
fn read(k: &[Kind], a: usize, b: usize) -> Reading {
    let k = &k[a..b.min(k.len())];
    let settle =
        (0..k.len().saturating_sub(4)).find(|&i| k[i..i + 5].iter().all(|v| *v == Kind::Note));
    let first = k.iter().position(|v| *v != Kind::Quiet).unwrap_or(0);
    let (mut wrong, mut crack, mut fall, mut run) = (0, 0, 0, 0);
    if let Some(s) = settle {
        for v in &k[first.min(s)..s] {
            crack += 1;
            if matches!(v, Kind::Up | Kind::Down) {
                wrong += 1;
            }
        }
        for v in &k[s..] {
            if *v == Kind::Note {
                run = 0;
            } else {
                run += 1;
                fall = fall.max(run);
            }
        }
    }
    Reading {
        settle_ms: settle.map(|s| 10 * s),
        wrong_ms: 10 * wrong,
        crack_ms: 10 * crack,
        fall_ms: 10 * fall,
    }
}

fn verdict(r: &Reading) -> Option<String> {
    match r.settle_ms {
        None => Some("never on its note".into()),
        Some(s) if s > SETTLE_MS => Some(format!("settles at {s} ms")),
        _ if r.wrong_ms > WRONG_MS => Some(format!("an octave off for {} ms first", r.wrong_ms)),
        _ if r.fall_ms > FALL_MS => Some(format!("leaves its note for {} ms", r.fall_ms)),
        _ => None,
    }
}

/// One instrument playing: events at sample positions, a callback per 64-sample block.
fn play(s: Settings, secs: f64, mut each: impl FnMut(&mut Halitus, usize)) -> Vec<f32> {
    let mut c = Halitus::new(RATE);
    c.set(&s);
    let n = (secs * RATE as f64) as usize;
    let mut l = vec![0.0f32; n];
    let mut r = vec![0.0f32; n];
    let mut at = 0;
    while at < n {
        each(&mut c, at);
        let end = (at + 64).min(n);
        c.process(&mut l[at..end], &mut r[at..end]);
        at = end;
    }
    l
}

/// The faults the map found and round 29 left open, each with its cause (`docs/round51/sax.md`,
/// *Round 29*): a case of these notes may fail; any other may not, and one of these that passes
/// is reported so the list shrinks with the fixes. The second register's first notes start in the
/// first for 50-140 ms (the reference does too; 106 of 107 real takes start right): alto 65,
/// tenor 60-62 and 74. Tenor 75 speaks in 270-690 ms; tenor 66 pp and p leave the note for 140
/// ms. The tenor's are reported, not changed (its three approved cuts stay bit for bit).
const KNOWN: &[(Instrument, u8)] = &[
    // round 29b: read at the map's octave (half the period over 0.80), the low notes show what
    // the Python map shows on DSP 52 too: at f and ff, 55-57 start an octave up for 50-290 ms
    // (55 ff on 7 seeds of 8); at mf-f, 51 and 54 leave their note for 60-80 ms. Open faults,
    // not accepted: round 30's plan takes them after the second register's starts
    (Instrument::Alto, 51),
    (Instrument::Alto, 54),
    (Instrument::Alto, 55),
    (Instrument::Alto, 56),
    (Instrument::Alto, 57),
    (Instrument::Alto, 65),
    // round 29b: between mf and f (f's scaled bore, taken whole) it goes up the octave for
    // 60-440 ms on every seed, its odd partials 15 dB under its even ones; as in DSP 51
    (Instrument::Alto, 77),
    (Instrument::Tenor, 60),
    (Instrument::Tenor, 61),
    (Instrument::Tenor, 62),
    (Instrument::Tenor, 66),
    (Instrument::Tenor, 74),
    (Instrument::Tenor, 75),
];

struct Map {
    fails: Vec<String>,
    known: Vec<String>,
    lines: Vec<String>,
}

impl Map {
    fn note(&mut self, inst: Instrument, midi: u8, case: String, r: Reading) {
        let v = verdict(&r);
        self.lines.push(format!(
            "{case}\tsettle {:?}\tcrack {}\twrong {}\tfall {}\t{}",
            r.settle_ms,
            r.crack_ms,
            r.wrong_ms,
            r.fall_ms,
            v.clone().unwrap_or_else(|| "ok".into())
        ));
        if let Some(v) = v {
            if KNOWN.contains(&(inst, midi)) {
                self.known.push(format!("{case}: {v}"));
            } else {
                self.fails.push(format!("{case}: {v}"));
            }
        }
    }
}

#[test]
fn every_semitone_sounds_its_note_at_every_dynamic_and_gesture() {
    let full = full();
    let seeds: Vec<u32> = if full { (1..=8).collect() } else { vec![1] };
    let held = if full { 1.5 } else { 0.7 };
    let mut map = Map {
        fails: Vec::new(),
        known: Vec::new(),
        lines: Vec::new(),
    };
    for inst in [Instrument::Alto, Instrument::Tenor] {
        let (lo, hi) = inst.range();
        for midi in lo..=hi {
            let near = near_change(inst, midi);
            let f = hz(midi as f64);
            // round 29b: beside a change the in-between velocities play three seeds of 1.5 s
            // (alto 77 between mf and f leaves for the octave above 0.1-1 s in, on some seeds
            // only); the rest one seed
            let note_seeds: Vec<u32> = if !full && near {
                vec![1, 2, 3]
            } else {
                seeds.clone()
            };
            for &seed in &note_seeds {
                let extra = !full && seed > 1;
                let base = Settings {
                    instrument: inst,
                    seed,
                    ..Settings::default()
                };
                // the marks and halfway between them; mf with the jaw's vibrato
                for step in 0..=9 {
                    // round 29b: the in-between velocities at every note (alto 77's octave
                    // jump lives between mf and f); the vibrato near the changes only
                    let between = step % 2 == 1 && step < 9;
                    if (step == 9 && !(full || near)) || (extra && !between) {
                        continue;
                    }
                    let held = if !full && near && between { 1.5 } else { held };
                    let (d, s) = if step == 9 {
                        (
                            2.0,
                            Settings {
                                vib_cents: 18.0,
                                vib_rate: 5.2,
                                ..base
                            },
                        )
                    } else {
                        (step as f64 / 2.0, base)
                    };
                    let v = velocity_at(d);
                    let x = play(s, held + 0.1, |c, at| {
                        if at == 0 {
                            c.note_on(midi, v, 1);
                        }
                    });
                    let k = frames(&x, &|_| f);
                    let tag = if step == 9 {
                        "mf+vib".into()
                    } else {
                        format!("d{d}")
                    };
                    map.note(
                        inst,
                        midi,
                        format!("{inst:?} {midi} {tag} seed {seed}"),
                        read(&k, 0, k.len()),
                    );
                }
                if !(full || near) || extra {
                    continue;
                }
                // a swell from p to ff on one note (the expression pedal), 1.6 s
                let s = Settings {
                    dyn_src: DynSource::Expression,
                    ..base
                };
                let x = play(s, 2.0, |c, at| {
                    let t = at as f64 / RATE as f64;
                    let cc = 0.25 + 0.75 * ((t - 0.3) / 1.6).clamp(0.0, 1.0);
                    c.controller(11, cc as f32);
                    if at == 0 {
                        c.note_on(midi, 0.5, 1);
                    }
                });
                let k = frames(&x, &|_| f);
                map.note(
                    inst,
                    midi,
                    format!("{inst:?} {midi} swell seed {seed}"),
                    read(&k, 0, k.len()),
                );
                // a bend a semitone down and back, then up and back (mf), the note following it;
                // the top note bends down only (a semitone up is past the instrument's range)
                let up = if midi == hi { 0.0 } else { 1.0 };
                let bend = |t: f64| -> f64 {
                    let tri = |t0: f64| {
                        ((t - t0) / 0.25).clamp(0.0, 1.0) - ((t - t0 - 0.5) / 0.25).clamp(0.0, 1.0)
                    };
                    -tri(0.4) + up * tri(1.4)
                };
                let v = velocity_at(2.0);
                let x = play(base, 2.4, |c, at| {
                    if at == 0 {
                        c.note_on(midi, v, 1);
                    }
                    c.pitch_bend(bend(at as f64 / RATE as f64) as f32);
                });
                let k = frames(&x, &|k| f * crate::math::exp2(bend(k as f64 * 0.01) / 12.0));
                map.note(
                    inst,
                    midi,
                    format!("{inst:?} {midi} bend seed {seed}"),
                    read(&k, 0, k.len()),
                );
            }
        }
        // slurs across the break and the top's change of bore, up and back, at mf
        let (brk, top) = match inst {
            Instrument::Alto => (65u8, 78u8),
            Instrument::Tenor => (60, 73),
        };
        for (name, a, b) in [
            ("semitone", brk - 1, brk),
            ("fifth", brk - 3, brk + 4),
            ("octave", brk - 5, brk + 7),
            ("top", top - 1, top),
            ("top fifth", top - 5, top + 2),
        ] {
            let b = b.min(inst.range().1);
            for &seed in &seeds {
                let s = Settings {
                    instrument: inst,
                    seed,
                    ..Settings::default()
                };
                let v = velocity_at(2.0);
                let on = [(0.0, a), (0.8, b), (1.6, a)];
                let x = play(s, 2.5, |c, at| {
                    for (i, &(t, m)) in on.iter().enumerate() {
                        let p = (t * RATE as f64) as usize;
                        if at == p {
                            c.note_on(m, v, i as u64 + 1);
                        }
                        if i > 0 && at == p + 2560 {
                            c.note_off(on[i - 1].1, i as u64);
                        }
                    }
                    if at == (2.4 * RATE as f64) as usize {
                        c.note_off(a, 3);
                    }
                });
                for (i, &(t, m)) in on.iter().enumerate().skip(1) {
                    let fm = hz(m as f64);
                    let k = frames(&x, &|_| fm);
                    let a0 = (t * 100.0) as usize;
                    map.note(
                        inst,
                        m,
                        format!("{inst:?} slur {name} {} -> {m} seed {seed}", on[i - 1].1),
                        read(&k, a0, a0 + 75),
                    );
                }
            }
        }
    }
    if let Ok(p) = std::env::var("CANTUS_HALITUS_COVER_DUMP") {
        std::fs::write(p, map.lines.join("\n") + "\n").unwrap();
    }
    // the known faults, shown so the list is kept honest (`--nocapture`)
    println!(
        "{} of {} cases fail at the known notes:\n{}",
        map.known.len(),
        map.lines.len(),
        map.known.join("\n")
    );
    for &(inst, midi) in KNOWN {
        let tag = format!("{inst:?} {midi} ");
        assert!(
            map.lines
                .iter()
                .any(|l| l.starts_with(&tag) && !l.ends_with("ok")),
            "{inst:?} {midi} no longer fails: take it off KNOWN"
        );
    }
    assert!(
        map.fails.is_empty(),
        "{} of {} cases:\n{}",
        map.fails.len(),
        map.lines.len(),
        map.fails.join("\n")
    );
}
