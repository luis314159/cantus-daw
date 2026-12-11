//! What the arrangement's calm dress says and remembers (round 48, ADR 0186): the line
//! under a track's name that says what it plays and where it comes from (idea A8), which
//! tracks are kits and how light each lane of one is, a comp's name, and the tracks that
//! went over full scale. The words are built once an edit.

use super::super::look::{self, HeadMeters};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use cantus_core::audio::TrackInput;
use cantus_core::play_profile_inst::{profile_of, Family};
use cantus_core::{InstrumentSpec, Track};

/// The line under the name: "Fides · Sub" (the instrument and the preset it was set from),
/// "Input 1 · mono" (an audio track's input), "Comp A", or what a frozen one froze.
pub fn line2(app: &CantusApp, tr: &Track) -> String {
    let audio = super::super::head::is_audio(tr);
    if let Some(i) = tr.input.as_ref().filter(|_| audio || tr.armed) {
        return input(i);
    }
    if tr.frozen.is_some() {
        return super::super::head::line2(app, tr);
    }
    if audio {
        return if tr.clips.iter().any(|c| c.comp && c.lane == 0) {
            tf("comping.chip", &[("name", &comp(tr))])
        } else {
            t("arrange.kind.audio")
        };
    }
    let name = match &tr.instrument {
        InstrumentSpec::External(x) => return x.name.clone(),
        spec => crate::swap::instrument_name(spec),
    };
    let preset = match app.pulsus.kit_name.get(&tr.id) {
        Some(key) => Some(t(key)),
        None => app.inst.preset.get(&tr.id).cloned(),
    };
    match preset.filter(|p| !p.trim().is_empty()) {
        Some(p) => format!("{name} \u{b7} {p}"),
        None => name,
    }
}

/// "Input 1 · mono", by the interface's own name for the channel where it gives one.
fn input(i: &TrackInput) -> String {
    let mut name = String::new();
    if !crate::audio_setup::names::write_input(i.first as usize, i.stereo, &mut name) {
        let n = u32::from(i.first) + 1;
        name = if i.stereo {
            tf("arrange_look.input.two", &[("n", &n), ("m", &(n + 1))])
        } else {
            tf("arrange_look.input.one", &[("n", &n)])
        };
    }
    tf(
        if i.stereo {
            "arrange_look.input.stereo"
        } else {
            "arrange_look.input.mono"
        },
        &[("name", &name)],
    )
}

/// The name of the comp that plays.
fn comp(tr: &Track) -> String {
    tr.comps
        .get(tr.active_comp as usize)
        .map_or_else(|| cantus_core::comp::letter(0), |c| c.name.clone())
}

/// Per track: whether it is played as a kit, its lightness among the lanes of one kit, its
/// comp's words.
pub fn refresh(
    app: &CantusApp,
    kit: &mut Vec<bool>,
    step: &mut Vec<i8>,
    comps: &mut Vec<Option<(String, String)>>,
) {
    let tracks = &app.project().tracks;
    kit.clear();
    kit.extend(tracks.iter().map(|t| {
        !t.score.drum_names.is_empty()
            || profile_of(&t.instrument, t.tech_map.as_deref()).family == Family::Drums
    }));
    step.clear();
    step.resize(tracks.len(), 0);
    // A run of kit tracks of one colour reads as one kit: its lanes a step apart.
    let mut from = 0;
    for i in 1..=tracks.len() {
        let same = i < tracks.len() && kit[i] && kit[from] && tracks[i].color == tracks[from].color;
        if same {
            continue;
        }
        if i - from > 1 {
            for (j, s) in step[from..i].iter_mut().enumerate() {
                *s = [1, 0, -1][j % 3];
            }
        }
        from = i;
    }
    comps.clear();
    comps.extend(tracks.iter().map(comp_words));
}

/// "Voz · Comp A" and "· 3 de 5 tomas".
fn comp_words(tr: &Track) -> Option<(String, String)> {
    if !tr.clips.iter().any(|c| c.comp && c.lane == 0) {
        return None;
    }
    let mut all = [false; 256];
    let mut used = [false; 256];
    for c in &tr.clips {
        if c.lane > 0 {
            all[usize::from(c.lane)] = true;
        } else if c.comp {
            if let Some(take) = crate::comping::take_of(tr, c) {
                used[usize::from(take.lane)] = true;
            }
        }
    }
    let count = |v: &[bool; 256]| v.iter().filter(|x| **x).count();
    let name = tf(
        "arrange_look.comp",
        &[("name", &tr.name), ("comp", &comp(tr))],
    );
    let takes = if count(&all) > 0 {
        tf(
            "arrange_look.comp.takes",
            &[("used", &count(&used)), ("all", &count(&all))],
        )
    } else {
        String::new()
    };
    Some((name, takes))
}

/// Remember the tracks that went over full scale while the song plays (the mark stays until
/// it is clicked). Nothing while the headers draw no meters.
pub fn went_over(app: &mut CantusApp) {
    let l = look::now();
    if !look::calm() || l.meters == HeadMeters::Off || !app.engine.is_playing() {
        return;
    }
    let m = app.engine.meters();
    for (i, t) in app
        .bus
        .project()
        .tracks
        .iter()
        .enumerate()
        .take(m.track_count)
    {
        if m.tracks[i] > 1.0 && !app.arrangement.over.contains(&t.id) {
            app.arrangement.over.push(t.id);
        }
    }
}
