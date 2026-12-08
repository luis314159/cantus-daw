//! r47:inserts — a strip straight to the interface's outputs (ADR 0181 §7). Nothing routed
//! so changes no sample; two strips into outputs 3-4 sum there to the sample, and the master
//! keeps the rest; delay compensation lands them with what the master plays (its chain's
//! latency) and holds the master back for a later one; a device without those outputs
//! plays them on the master (and says so); the mixdown (offline, every processor but the
//! device's) plays each one on the master whatever output it names, to the bit, and the
//! master and outputs 3-4 together on an eight-output device are that mix; outputs 1-2 stay
//! where they are when the master moves to another pair; and the cue is the master's mix
//! without them, wherever the main pair is.

mod support;
use cantus_core::*;
use cantus_engine::routing;
use cantus_engine::*;
use std::sync::Arc;
use support::*;

const SR: f64 = 48_000.0;

fn lead(p: &Project) -> StripId {
    p.tracks[0].strip.unwrap()
}

fn bass(p: &Project) -> StripId {
    p.tracks[1].strip.unwrap()
}

fn route(p: &mut Project, s: StripId, out: Option<DeviceOut>) {
    p.strip_mut(s).unwrap().device_out = out;
}

/// `p` played through the application's handle at `channels` outputs, `frames` long, as the
/// device's callback plays it with the master on 1-2 and no cue.
fn play(p: &Project, channels: usize, frames: usize) -> (Vec<f32>, EngineStats) {
    play_routed(p, channels, frames, &routing::OutputRouting::default())
}

/// As [`play`], in the device's callback's order with `r`'s routing: the processor, the
/// routing (the main pair, the cue), what was kept aside for outputs 1-2.
fn play_routed(
    p: &Project,
    channels: usize,
    frames: usize,
    r: &routing::OutputRouting,
) -> (Vec<f32>, EngineStats) {
    let (mut h, mut proc_) = EngineHandle::manual(SR);
    proc_.prepare_device_outs();
    let mut snap = (*h.compile(p, 1)).clone();
    snap.loop_region = None;
    h.set_snapshot(Arc::new(snap));
    h.seek(Ticks::ZERO);
    h.play();
    let sizes = [128usize, 333, 512, 96, 1024, 17];
    let mut tone = routing::Tone::default();
    let mut out = Vec::with_capacity(frames * channels);
    let mut i = 0;
    while out.len() / channels < frames {
        let n = sizes[i % sizes.len()].min(frames - out.len() / channels);
        i += 1;
        let mut buf = vec![0f32; n * channels];
        proc_.process(&mut buf, channels);
        routing::route(&mut buf, channels, SR, r.read(), &mut tone);
        proc_.add_held_outs(&mut buf, channels);
        h.poll();
        out.extend_from_slice(&buf);
    }
    (out, *proc_.stats())
}

/// Channels `c` and `c + 1` of an interleaved `channels`-wide buffer, as a stereo pair.
fn pair(x: &[f32], channels: usize, c: usize) -> Vec<f32> {
    x.chunks_exact(channels)
        .flat_map(|f| [f[c], f[c + 1]])
        .collect()
}

fn same_bits(a: &[f32], b: &[f32], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}: lengths");
    if let Some(i) = a
        .iter()
        .zip(b)
        .position(|(x, y)| x.to_bits() != y.to_bits())
    {
        panic!("{what}: sample {i} differs: {} vs {}", a[i], b[i]);
    }
}

fn loud(x: &[f32]) -> bool {
    x.iter().any(|v| v.abs() > 1e-4)
}

/// The first frame of a stereo pair louder than a whisper.
fn onset(x: &[f32]) -> usize {
    x.chunks_exact(2)
        .position(|f| f[0].abs() > 1e-4 || f[1].abs() > 1e-4)
        .expect("something plays")
}

fn frames_of(p: &Project) -> usize {
    render_of(p).len() / 2
}

#[test]
fn nothing_routed_to_the_device_changes_no_sample() {
    let p = demo_project();
    let n = frames_of(&p);
    let (two, _) = play(&p, 2, n);
    let (eight, stats) = play(&p, 8, n);
    same_bits(
        &pair(&eight, 8, 0),
        &two,
        "the master on 1-2 at eight outputs",
    );
    assert!(loud(&two));
    for c in [2, 4, 6] {
        assert!(
            !loud(&pair(&eight, 8, c)),
            "outputs {}-{} silent",
            c + 1,
            c + 2
        );
    }
    assert_eq!(stats.outputs_fallen, 0);
}

#[test]
fn two_strips_into_outputs_three_and_four_sum_there_to_the_sample() {
    let mut p = demo_project();
    let (l, b) = (lead(&p), bass(&p));
    let n = frames_of(&p);
    // Apart: the lead on 3-4, the bass on 5-6.
    route(&mut p, l, Some(DeviceOut::stereo(2)));
    route(&mut p, b, Some(DeviceOut::stereo(4)));
    let (apart, _) = play(&p, 8, n);
    // Together on 3-4.
    route(&mut p, b, Some(DeviceOut::stereo(2)));
    let (together, stats) = play(&p, 8, n);
    assert_eq!(stats.outputs_fallen, 0);
    let (lead_out, bass_out) = (pair(&apart, 8, 2), pair(&apart, 8, 4));
    assert!(loud(&lead_out) && loud(&bass_out));
    let sum: Vec<f32> = lead_out.iter().zip(&bass_out).map(|(a, b)| a + b).collect();
    same_bits(&pair(&together, 8, 2), &sum, "3-4 is the two strips' sum");
    same_bits(
        &pair(&together, 8, 0),
        &pair(&apart, 8, 0),
        "the master keeps the rest",
    );
    // Mono: the strip's middle on one channel.
    route(&mut p, b, None);
    route(&mut p, l, Some(DeviceOut::mono(6)));
    let (mono, _) = play(&p, 8, n);
    let mid: Vec<f32> = lead_out
        .chunks_exact(2)
        .map(|f| (f[0] + f[1]) * 0.5)
        .collect();
    let ch7: Vec<f32> = mono.chunks_exact(8).map(|f| f[6]).collect();
    same_bits(&ch7, &mid, "output 7 is the lead's middle");
}

#[test]
fn compensation_lands_a_device_output_with_what_the_master_plays() {
    // Only the lead sounds; the master has a latent insert (a limiter's look-ahead).
    let mut p = demo_project();
    let (l, b) = (lead(&p), bass(&p));
    p.strip_mut(b).unwrap().muted = true;
    let n = frames_of(&p);
    let (dry, _) = play(&p, 8, n);
    let lim = p.make_effect(EffectKind::Limiter);
    p.master.effects.push(lim);
    let (on_master, _) = play(&p, 8, n);
    let heard = onset(&pair(&on_master, 8, 0));
    assert!(
        heard > onset(&pair(&dry, 8, 0)),
        "the master's limiter is latent"
    );
    route(&mut p, l, Some(DeviceOut::stereo(2)));
    let (on_device, _) = play(&p, 8, n);
    assert!(!loud(&pair(&on_device, 8, 0)), "the master is silent now");
    assert_eq!(
        onset(&pair(&on_device, 8, 2)),
        heard,
        "the lead on 3-4 leaves with what the master plays"
    );
    // And the master waits for a later one: the lead's own latent insert, the bass on the
    // master, lands with the lead whichever way the lead goes.
    let mut q = demo_project();
    let l = lead(&q);
    let mut lim = q.make_effect(EffectKind::Limiter);
    lim.spec.set("gain", 0.0);
    q.effects_of_mut(l).unwrap().push(lim);
    let bass_only = |mut x: Project, mute: StripId| {
        x.strip_mut(mute).unwrap().muted = true;
        x
    };
    let n = frames_of(&q);
    let (bass_with_lead_on_master, _) = play(&bass_only(q.clone(), l), 8, n);
    let (bass_alone, _) = play(&bass_only(demo_project(), l), 8, n);
    assert!(
        onset(&pair(&bass_with_lead_on_master, 8, 0)) > onset(&pair(&bass_alone, 8, 0)),
        "the lead's limiter holds the bass back"
    );
    route(&mut q, l, Some(DeviceOut::stereo(2)));
    let (bass_with_lead_on_device, _) = play(&bass_only(q.clone(), l), 8, n);
    assert_eq!(
        onset(&pair(&bass_with_lead_on_device, 8, 0)),
        onset(&pair(&bass_with_lead_on_master, 8, 0)),
        "the master waits for the lead's latency either way"
    );
}

#[test]
fn a_device_without_the_outputs_plays_the_strip_on_the_master() {
    let mut p = demo_project();
    let n = frames_of(&p);
    let (before, _) = play(&p, 2, n);
    let l = lead(&p);
    route(&mut p, l, Some(DeviceOut::stereo(8)));
    let (fallen, stats) = play(&p, 2, n);
    same_bits(&fallen, &before, "on the master, never silent");
    assert_eq!(
        stats.outputs_fallen, 1,
        "and counted, for the interface to say"
    );
    let (four, stats) = play(&p, 4, n);
    same_bits(
        &pair(&four, 4, 0),
        &before,
        "four outputs: still the master",
    );
    assert_eq!(stats.outputs_fallen, 1);
    let (ten, stats) = play(&p, 10, n);
    assert_eq!(stats.outputs_fallen, 0);
    assert!(loud(&pair(&ten, 10, 8)), "ten outputs: on 9-10");
}

#[test]
fn the_mixdown_sums_a_device_output_into_the_master() {
    let mut p = demo_project();
    let l = lead(&p);
    // Whatever output the strip names, the mixdown plays it on the master: the same mix as
    // the strip on the master, to the bit (review: a render's two channels once "had"
    // outputs 1-2, so stereo(0) and mono(0) were added after the master's fader, mono on
    // the left only).
    let on_master = render_of(&p);
    for out in [
        DeviceOut::stereo(0),
        DeviceOut::mono(0),
        DeviceOut::mono(1),
        DeviceOut::stereo(2),
        DeviceOut::mono(7),
    ] {
        route(&mut p, l, Some(out));
        same_bits(
            &render_of(&p),
            &on_master,
            &format!("the mixdown with {out:?}"),
        );
    }
    // And with the master's own inserts and fader in the way.
    let mut q = p.clone();
    route(&mut q, l, None);
    let lim = q.make_effect(EffectKind::Limiter);
    q.master.effects.push(lim);
    q.master.gain_db = -6.0;
    let shaped = render_of(&q);
    route(&mut q, l, Some(DeviceOut::stereo(0)));
    same_bits(
        &render_of(&q),
        &shaped,
        "stereo(0) through the master's chain",
    );
    route(&mut q, l, Some(DeviceOut::mono(0)));
    same_bits(
        &render_of(&q),
        &shaped,
        "mono(0) through the master's chain",
    );

    route(&mut p, l, Some(DeviceOut::stereo(2)));
    let offline = render_of(&p);
    let n = offline.len() / 2;
    // Offline: as the engine on a two-output device plays it, to the bit.
    let (two, _) = play(&p, 2, n);
    same_bits(&two, &offline, "offline vs a two-output device");
    // And the master plus outputs 3-4 on an eight-output device (the master at unity, no
    // master insert): the same mix, but for the order of one addition.
    let (eight, _) = play(&p, 8, n);
    let (m, d) = (pair(&eight, 8, 0), pair(&eight, 8, 2));
    let worst = m
        .iter()
        .zip(&d)
        .zip(&offline)
        .map(|((a, b), o)| (a + b - o).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-5, "master + 3-4 vs the mixdown: {worst}");
}

#[test]
fn outputs_one_and_two_stay_when_the_master_moves_to_another_pair() {
    let mut p = demo_project();
    let l = lead(&p);
    let n = 4096;
    let (master_alone, _) = play(
        &{
            let mut q = p.clone();
            q.strip_mut(l).unwrap().muted = true;
            q
        },
        8,
        n,
    );
    route(&mut p, l, Some(DeviceOut::stereo(0)));
    let (lead_alone, _) = play(
        &{
            let mut q = p.clone();
            let b = bass(&q);
            q.strip_mut(b).unwrap().muted = true;
            q
        },
        8,
        n,
    );
    let r = routing::OutputRouting::default();
    r.set_main(2);
    let (out, _) = play_routed(&p, 8, n, &r);
    same_bits(
        &pair(&out, 8, 0),
        &pair(&lead_alone, 8, 0),
        "the lead stays on 1-2",
    );
    same_bits(
        &pair(&out, 8, 2),
        &pair(&master_alone, 8, 0),
        "the master on 3-4",
    );
}

#[test]
fn the_cue_is_the_masters_mix_without_the_strips_into_device_outputs() {
    let mut p = demo_project();
    let l = lead(&p);
    let n = 4096;
    let master_alone = {
        let mut q = p.clone();
        q.strip_mut(l).unwrap().muted = true;
        pair(&play(&q, 8, n).0, 8, 0)
    };
    let lead_alone = {
        let mut q = p.clone();
        let b = bass(&q);
        q.strip_mut(b).unwrap().muted = true;
        pair(&play(&q, 8, n).0, 8, 0)
    };
    // One rule wherever the main pair is: the lead on 1-2 and on 3-4, the master on 1-2 and
    // on 3-4, a cue on 7-8 at unity.
    for (lead_on, main) in [(0u16, 0u16), (0, 2), (2, 0), (4, 2)] {
        route(&mut p, l, Some(DeviceOut::stereo(lead_on)));
        let r = routing::OutputRouting::default();
        r.set_main(main);
        r.set_cue(Some((6, 1.0)));
        let (out, _) = play_routed(&p, 8, n, &r);
        let what = format!("the lead on {}, the master on {}", lead_on + 1, main + 1);
        same_bits(
            &pair(&out, 8, 6),
            &master_alone,
            &format!("{what}: the cue"),
        );
        if lead_on != main {
            same_bits(
                &pair(&out, 8, usize::from(main)),
                &master_alone,
                &format!("{what}: the main pair"),
            );
            same_bits(
                &pair(&out, 8, usize::from(lead_on)),
                &lead_alone,
                &format!("{what}: the lead's pair"),
            );
        }
    }
}
