//! **A baked Tympanum piece, end to end** (round 43, BACKLOG §4c.3): through the real engine,
//! the way a user reaches it — a song whose kick is baked, rendered by `render`, which builds
//! the units, starts the bakes (`inst::units_for` → `tympanum_bake::prepare`), waits for them
//! and plays them. The kick costs 35.6 % of a core computed and 0.17 % baked (`baked_cost`).
//!
//! **What a bake is, said exactly**, because these tests are what says it. A baked piece is a
//! *sampled kit of itself* — the best one that could be made, since every take is a real stroke
//! of this drum's physics and not a fit of it (round 43 measured a free fit at 4.37 dB per
//! cell, further than a different stroke of the same drum). So:
//!
//! - a stroke on a drum at rest **is** the live voice's own stroke, to the bit, through the
//!   whole engine — the mics, the bleed, the room, the outputs;
//! - every stroke holds its level, in a groove as much as apart;
//! - and what it cannot carry is the drum's **memory**: a take was recorded from rest and
//!   cannot know that the head is still moving, nor how long the song waited. Three things
//!   follow — velocity is quantised to the layers, the takes come round again, and an
//!   overlapping stroke differs — each of them measured below rather than described.
//!
//! The live voice is one click away, and that is the whole design: pay for the piece you are
//! still sculpting.

use cantus_core::inst::tympanum::bake::BAKE_KEY;
use cantus_core::inst::tympanum::KIT_KEY;
use cantus_core::*;
use cantus_engine::inst::tympanum_bake as bakes;
use cantus_engine::{render, RenderOptions};
use std::sync::Arc;

/// Frames a second, interleaved stereo.
const SEC: usize = 2 * 48_000;

/// One of the bake's own velocities (a firm stroke): at these the baked take and the live
/// stroke are the same stroke, so the tests that compare bits use one.
fn layer_velocity() -> u8 {
    let v = cantus_dsp::pulsus::bake::BakeSpec::default().velocities;
    v[v.len() - 3]
}

fn takes() -> i64 {
    cantus_dsp::pulsus::bake::BakeSpec::default().takes as i64
}

/// The studio kit under model 3 (the struck pieces, ADR 0168): `strokes` kicks `every` beats
/// apart, struck at `vel`. Four beats at 120 bpm is two seconds — past a kick's ring, so each
/// stroke meets a drum at rest, which is the one condition a bake can hold exactly.
fn song_at(baked: Option<&str>, vel: u8, strokes: i64, every: i64) -> Project {
    let mut p = Project::new("baked");
    p.tempo_bpm = 120.0;
    let mut t = p.make_track("Drums");
    let mut s = NativeSpec::new(InstrumentKind::AcousticDrums);
    s.set_text(KIT_KEY, Some("model:studio".into())).unwrap();
    // Model 3: the struck pieces where one stands in a measured table's place.
    s.set("model", 3.0);
    if let Some(b) = baked {
        s.set_text(BAKE_KEY, Some(b.into())).unwrap();
    }
    t.instrument = InstrumentSpec::Native(s);
    let mut c = p.make_clip("Kicks", Ticks::ZERO, Ticks::beats(strokes.max(1) * every));
    for k in 0..strokes {
        c.notes
            .push(p.make_note(Ticks(k * every * PPQ), Ticks(PPQ / 8), 36, vel));
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

/// The song rendered once every bake it asks for is made and there ([`bake_first`]).
fn render_of(p: &Project, block: usize) -> Vec<f32> {
    render_with(p, block, true)
}

/// The song rendered as it stands, its bakes not awaited: for a song whose pieces have no
/// struck voice to bake (a piece the kit does not have), where waiting for one would demand a
/// bake that is rightly never made.
fn render_unbaked(p: &Project, block: usize) -> Vec<f32> {
    render_with(p, block, false)
}

fn render_with(p: &Project, block: usize, bake: bool) -> Vec<f32> {
    let snap = Arc::new(Snapshot::compile(p, 1));
    let opts = RenderOptions {
        tail_seconds: 0.5,
        block_frames: block,
        ..Default::default()
    };
    if bake {
        bake_first(&snap, opts.sample_rate as f32);
    }
    render(snap, &opts).unwrap().samples
}

/// The bakes a song asks for, made before it is rendered, and there when it is.
///
/// `render` waits for a song's bakes too, but only up to its own limit (two minutes,
/// `freeze_render`'s `SETTLE_MS`), and past it plays the piece's live voice — what a user's
/// render should do rather than hang. On a loaded machine (round 51: every engine test five
/// times its usual time) a bake outlasted it, the «baked» renders here were the live voice,
/// and two tests compared a live render with a baked one (`…_block_size_independent`) or a
/// live one with itself (`past_its_takes_…`). So these tests wait for the bake themselves, as
/// long as it takes, and check it is there: what they compare is a bake, never a clock.
fn bake_first(snap: &Snapshot, rate: f32) {
    let wanted: Vec<u16> = snap
        .tracks
        .iter()
        .filter_map(|t| t.instrument.native())
        .flat_map(cantus_core::inst::tympanum::bake::baked)
        .collect();
    if wanted.is_empty() {
        return;
    }
    bakes::prepare(snap, rate);
    let started = std::time::Instant::now();
    while wanted
        .iter()
        .any(|&n| bakes::progress("studio", n).is_some())
    {
        // A guard against a bake that never ends, not a measure of how long one takes.
        assert!(
            started.elapsed() < std::time::Duration::from_secs(30 * 60),
            "a bake still running after half an hour"
        );
        bakes::settle(1_000);
    }
    for &n in &wanted {
        assert!(
            bakes::ready_stale("studio", n).is_some(),
            "piece {n}'s bake was asked for and is not there: the render would play it live"
        );
    }
}

/// The studio kit's kick piece: the pad standing in the measured kick's table (4).
fn kick_piece() -> u16 {
    let m = cantus_engine::inst::tympanum::cache::warm_modelled("studio").expect("the studio kit");
    m.pads
        .iter()
        .find(|(_, _, s)| s.model == 5 && s.measured & !cantus_dsp::pulsus::MEASURED_FOOT == 4)
        .map(|(_, piece, _)| *piece)
        .expect("the kick stands in table 4")
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |a, v| a.max(v.abs()))
}

fn db(a: f32, b: f32) -> f32 {
    20.0 * cantus_dsp::math::log10((a / b.max(1e-12)).max(1e-12))
}

/// **The one that matters.** A stroke on a drum at rest, through the whole engine — the virtual
/// microphones, the bleed between the pieces, the room, the outputs, the render's own blocks —
/// is the live voice's own stroke, **sample for sample**. Everything a bake claims rests here:
/// what it plays is the physics itself, not a model of it.
#[test]
fn a_stroke_from_rest_is_the_live_voices_own_stroke_to_the_bit() {
    let piece = kick_piece().to_string();
    let v = layer_velocity();
    let live = render_of(&song_at(None, v, 1, 4), 512);
    let baked = render_of(&song_at(Some(&piece), v, 1, 4), 512);
    // The bake was really there: the piece played it, and the render waited for it.
    let (held, bytes) = bakes::held();
    assert!(held > 0, "no bake was made, so nothing is being compared");
    assert!(bytes > 1_000_000, "{bytes} bytes held for a kick's bake");
    let n = live.len().min(baked.len());
    assert!(n > SEC, "{} frames rendered", n / 2);
    let p = peak(&live[..n]);
    assert!(p > 0.01, "the kick is silent: peak {p}");
    // Over the whole of the stroke — two seconds, its ring and the room's tail with it.
    let whole = (2 * SEC).min(n);
    if let Some(i) = (0..whole).find(|&i| live[i] != baked[i]) {
        panic!(
            "they part at frame {} of {}: {} against {} ({:.1} dB under the peak)",
            i / 2,
            whole / 2,
            live[i],
            baked[i],
            db((live[i] - baked[i]).abs(), p)
        );
    }
}

/// And it does not depend on how the render is cut into blocks (ADR 0005's rule, through the
/// whole engine): the same file at 512 frames and at 333.
#[test]
fn the_baked_render_is_block_size_independent() {
    let piece = kick_piece().to_string();
    let v = layer_velocity();
    let a = render_of(&song_at(Some(&piece), v, 3, 4), 512);
    let b = render_of(&song_at(Some(&piece), v, 3, 4), 333);
    let n = a.len().min(b.len());
    assert!(n > SEC);
    assert_eq!(&a[..n], &b[..n], "the baked render depends on the block");
}

/// **Every stroke holds its level**, which is what a listener hears: strokes apart, where each
/// meets a drum at rest, and a four-on-the-floor groove where each lands inside the last one's
/// ring. The drum's memory is the one thing a take cannot carry, so the overlapping case is
/// *not* the same file — the number is printed here instead of being guessed at.
#[test]
fn every_stroke_holds_its_level_apart_and_in_a_groove() {
    let piece = kick_piece().to_string();
    let v = layer_velocity();
    // What the measurement says, and so what is held here. **Struck two seconds apart**: the
    // render's peaks 0.12 dB apart, a single stroke's up to 0.54 dB — the drum's memory of the
    // stroke before it, which a take recorded from rest does not have. **In a groove** whose
    // strokes land inside the last one's ring: up to 2.5 dB, because the contact is not linear
    // and a take cannot know the head is still moving. A sampled kit has exactly these limits
    // and no way out of them; here the live voice is one click away.
    for (every, name, bound) in [
        (4i64, "two seconds apart", 1.0f32),
        (1, "a 120 bpm groove", 3.0),
    ] {
        let live = render_of(&song_at(None, v, 4, every), 512);
        let baked = render_of(&song_at(Some(&piece), v, 4, every), 512);
        let n = live.len().min(baked.len());
        let step = SEC * every as usize / 2;
        let worst = (0..n).fold(0.0f32, |m, i| m.max((live[i] - baked[i]).abs()));
        println!(
            "a baked kick, {name}: {:.1} dB from the live one at worst, peaks {:.2} dB apart",
            db(worst, peak(&live[..n])),
            db(peak(&baked[..n]), peak(&live[..n]))
        );
        for k in 0..4usize {
            let w = |x: &[f32]| peak(&x[(k * step).min(n)..((k + 1) * step).min(n)]);
            let d = db(w(&baked), w(&live));
            assert!(
                d.abs() < bound,
                "{name}: stroke {k} is {d:.2} dB from the live one, over the {bound} dB this holds"
            );
        }
    }
}

/// **What a bake quantises.** Between its layers it plays the layer at or under the stroke — a
/// sampled kit's own rule — so a stroke there is a shade softer than the live one and nothing
/// else. The face says how many layers a bake will have before it makes one.
#[test]
fn a_stroke_between_layers_plays_the_layer_under_it() {
    let piece = kick_piece().to_string();
    let between = layer_velocity() + 4;
    let live = render_of(&song_at(None, between, 2, 4), 512);
    let baked = render_of(&song_at(Some(&piece), between, 2, 4), 512);
    let n = live.len().min(baked.len());
    let (a, b) = (peak(&live[..n]), peak(&baked[..n]));
    let d = db(b, a);
    assert!(
        (-2.0..=0.05).contains(&d),
        "a stroke between layers is {d:.2} dB from the live one (live {a}, baked {b})"
    );
    assert!(
        b <= a * 1.01,
        "the baked stroke is louder than the live one"
    );
}

/// **And the takes come round again** where the live voice goes on varying for ever. Past the
/// takes it holds, a baked piece plays a stroke it has played before — so the stroke that came
/// round is far nearer the first than the live voice's own new stroke is to its first, because
/// the live voice's strokes keep wandering by their causes. Why the face lets a piece be baked
/// with more takes, and what that costs in memory.
#[test]
fn past_its_takes_a_bake_comes_round_again() {
    let piece = kick_piece().to_string();
    let v = layer_velocity();
    let t = takes() as usize;
    let apart = |x: &[f32], a: usize, b: usize| {
        let step = SEC * 2;
        let w = |k: usize| &x[(k * step).min(x.len())..((k + 1) * step).min(x.len())];
        let (p, q) = (w(a), w(b));
        let n = p.len().min(q.len());
        db(
            (0..n).fold(0.0f32, |m, i| m.max((p[i] - q[i]).abs())),
            peak(p),
        )
    };
    let baked = render_of(&song_at(Some(&piece), v, takes() + 1, 4), 512);
    let live = render_of(&song_at(None, v, takes() + 1, 4), 512);
    let came_round = apart(&baked, 0, t);
    let wandered = apart(&live, 0, t);
    println!(
        "the stroke that came round: {came_round:.1} dB from the first; the live voice's: {wandered:.1} dB"
    );
    assert!(
        came_round < wandered - 6.0,
        "the round robin does not come back round: {came_round:.1} dB against {wandered:.1} dB"
    );
}

/// **A kit never asks a struck drum to be two drums.** A bake belongs to a kit piece, and the
/// bank gives each piece a drum of its own — but a table has only so many places
/// (`bake::places`: the tom tables two, the kick and the snare one). A kit with more toms than
/// that would put two of its pieces back on one drum, where the second's stroke re-tunes the
/// first's ring and neither can be baked alone. Held here for every modelled kit, because
/// nothing else would notice until a user did.
#[test]
fn no_kit_asks_a_struck_drum_to_be_two_drums() {
    let mut any = false;
    for kit in ["studio", "jazz"] {
        let Some(m) = cantus_engine::inst::tympanum::cache::warm_modelled(kit) else {
            continue;
        };
        let mut seen: Vec<(u8, u16)> = Vec::new();
        for (_, piece, s) in m.pads.iter() {
            if s.model != 5 {
                continue;
            }
            let table = s.measured & !cantus_dsp::pulsus::MEASURED_FOOT;
            if !cantus_dsp::pulsus::bake::can_bake(table) {
                continue;
            }
            if !seen.contains(&(table, *piece)) {
                seen.push((table, *piece));
            }
        }
        // The jazz kit's voices are measured off another set (its tables are offset), so no
        // struck drum stands in them at all and it has nothing to bake — which is right, and
        // is why this is a `continue` and not a failure.
        if seen.is_empty() {
            continue;
        }
        any = true;
        for (table, _) in seen.clone() {
            let n = seen.iter().filter(|(t, _)| *t == table).count();
            let places = cantus_dsp::pulsus::bake::places(table);
            assert!(
                n <= places,
                "{kit}: {n} pieces stand in table {table}, which holds {places}"
            );
        }
    }
    assert!(
        any,
        "no modelled kit has a struck piece: nothing was checked"
    );
}

/// A piece the song names that no struck piece stands in is simply not baked: the kit plays,
/// nothing is silent, and nothing is baked for it (a hi-hat under model 7 is still a table).
#[test]
fn a_piece_with_no_struck_voice_is_not_baked_and_still_sounds() {
    // Rendered without `bake_first`: it would demand a bake for piece 90, which rightly has
    // none (round 51, 7851f7682's helper went red here).
    let out = render_unbaked(&song_at(Some("90"), 100, 2, 1), 512);
    assert!(peak(&out) > 0.01, "the kit went silent");
    assert!(
        bakes::progress("studio", 90).is_none(),
        "a bake was started for a piece that is not there"
    );
    assert!(
        bakes::ready_stale("studio", 90).is_none(),
        "a bake was made for a piece that is not there"
    );
}
