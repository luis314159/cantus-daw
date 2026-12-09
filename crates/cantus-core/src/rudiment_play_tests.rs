use super::*;
use crate::inst::{InstrumentKind, NativeSpec};
use crate::instrument::InstrumentSpec;
use crate::model::Project;
use crate::play_profile::Tech;
use crate::play_profile_map::{TechMap, TechMapEntry, TechOut};

type Out = (i64, u8, u8, u64, i64, Option<NoteTech>);

fn kit(kind: InstrumentKind) -> (Project, Track) {
    let mut p = Project::new("Kit");
    let mut t = p.make_track("Drums");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(kind));
    (p, t)
}

fn strokes(t: &Track, tempo: &TempoMap, pitch: u8, techs: Option<NoteTech>) -> Vec<Out> {
    let player = Player::of(t);
    let mut got = Vec::new();
    play(
        &player,
        tempo,
        Ticks(9600),
        pitch,
        100,
        Ticks(960),
        NoteId(7),
        techs,
        &mut |at, p, v, tag, len, tq, _| got.push((at.0, p, v, tag.0, len.0, tq)),
    );
    got
}

fn ms_before(tempo: &TempoMap, ticks: i64) -> f64 {
    (tempo.seconds_at(9600.0) - tempo.seconds_at(ticks as f64)) * 1000.0
}

#[test]
fn a_note_without_a_rudiment_is_handed_on_untouched() {
    let (p, t) = kit(InstrumentKind::AcousticDrums);
    let tempo = p.tempo_map();
    let accent = Some(NoteTech::of(tech::ACCENT));
    assert_eq!(
        strokes(&t, &tempo, 38, accent),
        [(9600, 38, 100, 7, 960, accent)]
    );
    assert_eq!(
        strokes(&t, &tempo, 38, None),
        [(9600, 38, 100, 7, 960, None)]
    );
}

#[test]
fn a_flam_on_a_kit_without_its_figure_leads_by_thirty_ms() {
    let (p, t) = kit(InstrumentKind::Sampler);
    let tempo = p.tempo_map();
    let got = strokes(&t, &tempo, 38, Some(NoteTech::of(tech::FLAM)));
    assert_eq!(got.len(), 2);
    let (grace, main) = (got[0], got[1]);
    assert!((ms_before(&tempo, grace.0) - 30.0).abs() < 0.6, "{grace:?}");
    assert_eq!(grace.2, 45, "0.45 of the stroke");
    assert_eq!(
        grace.0 + grace.4,
        9600,
        "the grace ends where the stroke starts"
    );
    assert_ne!(grace.3, 7, "a voice of its own");
    assert_eq!(main, (9600, 38, 100, 7, 960, None));
    // A drag and a ruff: two and three graces, rising into the stroke.
    let drag = strokes(&t, &tempo, 38, Some(NoteTech::of(tech::DRAG)));
    assert_eq!(drag.len(), 3);
    assert!((ms_before(&tempo, drag[0].0) - 40.0).abs() < 0.6);
    assert!((ms_before(&tempo, drag[1].0) - 20.0).abs() < 0.6);
    let ruff = strokes(&t, &tempo, 38, Some(NoteTech::of(tech::RUFF)));
    assert_eq!(ruff.len(), 4);
    assert!((ms_before(&tempo, ruff[0].0) - 54.0).abs() < 0.6);
    assert!(ruff[0].2 < ruff[2].2);
}

#[test]
fn tympanums_snare_plays_its_own_figure_early_by_its_lead() {
    let (p, t) = kit(InstrumentKind::AcousticDrums);
    let tempo = p.tempo_map();
    let flam = strokes(&t, &tempo, 38, Some(NoteTech::of(tech::FLAM)));
    assert_eq!(flam.len(), 1);
    assert_eq!(flam[0].1, 91, "the studio kit's flam");
    assert!((ms_before(&tempo, flam[0].0) - f64::from(TYMPANUM_FLAM_LEAD_MS)).abs() < 0.6);
    assert_eq!(
        flam[0].0 + flam[0].4,
        9600 + 960,
        "it ends where the note ends"
    );
    let drag = strokes(&t, &tempo, 38, Some(NoteTech::of(tech::DRAG)));
    assert_eq!(drag[0].1, 92);
    let roll = strokes(&t, &tempo, 38, Some(NoteTech::of(tech::ROLL)));
    assert_eq!((roll.len(), roll[0].0, roll[0].1), (1, 9600, 94));
    // A spacing of its own, a rim shot, a ruff, a tom: Cantus's strokes.
    let own = strokes(
        &t,
        &tempo,
        38,
        Some(NoteTech::of(tech::FLAM).with(Tech::with(tech::FLAM, 24))),
    );
    assert_eq!((own.len(), own[0].1), (2, 38));
    assert!((ms_before(&tempo, own[0].0) - 24.0).abs() < 0.6);
    assert_eq!(
        strokes(&t, &tempo, 40, Some(NoteTech::of(tech::FLAM)))[0].1,
        40
    );
    assert_eq!(
        strokes(&t, &tempo, 38, Some(NoteTech::of(tech::RUFF))).len(),
        4
    );
    assert_eq!(
        strokes(&t, &tempo, 48, Some(NoteTech::of(tech::FLAM))).len(),
        2
    );
}

#[test]
fn a_hosted_kits_map_sends_a_rudiment_it_names_and_cantus_plays_the_rest() {
    let (p, mut t) = kit(InstrumentKind::Sampler);
    t.tech_map = Some(Box::new(TechMap {
        entries: vec![TechMapEntry {
            tech: tech::FLAM,
            out: vec![TechOut::Key {
                key: 20,
                velocity: 100,
            }],
        }],
        ..TechMap::default()
    }));
    let tempo = p.tempo_map();
    let flam = Some(NoteTech::of(tech::FLAM));
    assert_eq!(
        strokes(&t, &tempo, 38, flam),
        [(9600, 38, 100, 7, 960, flam)]
    );
    assert_eq!(
        strokes(&t, &tempo, 38, Some(NoteTech::of(tech::DRAG))).len(),
        3
    );
}

#[test]
fn a_roll_strikes_on_its_rate_through_the_note() {
    let (p, t) = kit(InstrumentKind::Sampler);
    let tempo = p.tempo_map();
    let got = strokes(&t, &tempo, 38, Some(NoteTech::of(tech::ROLL)));
    assert_eq!(got.len(), 8);
    assert!(got
        .iter()
        .enumerate()
        .all(|(k, s)| s.0 == 9600 + 120 * k as i64));
    assert_eq!((got[0].2, got[1].2, got[2].2), (100, 80, 74));
    assert_eq!(got[0].3, 7);
    let six = strokes(
        &t,
        &tempo,
        38,
        Some(NoteTech::of(tech::ACCENT).with(Tech::with(tech::ROLL, 6))),
    );
    assert_eq!(six.len(), 6);
    assert_eq!(six[1].0 - six[0].0, 160);
    assert_eq!(six[0].5, Some(NoteTech::of(tech::ACCENT)), "the rest stays");
}
