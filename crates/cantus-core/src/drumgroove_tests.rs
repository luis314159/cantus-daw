//! The groove model, its text format, the kit maps, placement, the validator and the
//! lookups (ADR 0178).

use super::*;
use crate::drumgroove_check::{self as check, limbs_can_play};
use crate::drumgroove_kit::{self as kit, Figure, KitMap};
use crate::drumgroove_lib::{Filter, GrooveLib, STYLES};
use crate::drumgroove_text::{self as text, glyph_velocity, velocity_glyph, CC0_LINE};
use crate::time::{Ticks, TimeSignature};

const SAMPLE: &str = "# SPDX-License-Identifier: CC0-1.0
style test
meter 4/4
feel swing16 60
tempo 80-120

groove a Swung sixteenths
kind verse
intensity 2
bars 1
tags sixteenths
hat     |xxxxxxxxxxxxxxxx|
snare +6 |----X-------X---|
kick    |x-------x-------|
hit 1:4:720 hat.open 77 -5

groove f One-beat fill
kind fill
intensity 3
length beat
tags snare
snare   |sxxX|
";

#[test]
fn roles_have_stable_unique_ids_and_round_trip() {
    let mut ids: Vec<&str> = Role::ALL.iter().map(|r| r.id()).collect();
    for r in Role::ALL {
        assert_eq!(Role::from_id(r.id()), Some(r));
        let j = serde_json::to_string(&r).unwrap();
        assert_eq!(serde_json::from_str::<Role>(&j).unwrap(), r);
    }
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), Role::ALL.len());
    assert_eq!(Role::from_id("cymbal"), None);
    assert!(Role::Kick.is_foot() && Role::HatPedal.is_foot() && !Role::HatClosed.is_foot());
    assert_eq!(Role::Kick.limbs(true).len(), 2);
    assert_eq!(Role::Kick.limbs(false), &[Limb::RightFoot]);
}

#[test]
fn section_kinds_from_section_names_in_both_languages() {
    use SectionKind::*;
    for (n, k) in [
        ("Intro", Some(Intro)),
        ("Verse 2", Some(Verse)),
        ("Estrofa", Some(Verse)),
        ("Pre-chorus", Some(PreChorus)),
        ("Precoro", Some(PreChorus)),
        ("Coro", Some(Chorus)),
        ("Estribillo final", Some(Chorus)),
        ("Puente", Some(Bridge)),
        ("Outro", Some(Ending)),
        ("Final", Some(Ending)),
        ("Melody", None),
    ] {
        assert_eq!(SectionKind::from_section_name(n), k, "{n}");
    }
    for k in SectionKind::ALL {
        assert_eq!(SectionKind::from_id(k.id()), Some(k));
    }
}

#[test]
fn fill_lengths_follow_the_metre_s_pulse() {
    let m = |n, d| TimeSignature::new(n, d);
    let t = |l: FillLength, n, d| l.ticks(m(n, d)).0;
    assert_eq!(
        [
            t(FillLength::Beat, 4, 4),
            t(FillLength::Half, 4, 4),
            t(FillLength::Bar, 4, 4),
            t(FillLength::TwoBars, 4, 4)
        ],
        [960, 1920, 3840, 7680]
    );
    // 3/4: the half is the last two beats.
    assert_eq!(
        [t(FillLength::Beat, 3, 4), t(FillLength::Half, 3, 4)],
        [960, 1920]
    );
    // 6/8: the pulse is a dotted quarter, and the half bar is that pulse.
    assert_eq!(
        [
            t(FillLength::Beat, 6, 8),
            t(FillLength::Half, 6, 8),
            t(FillLength::Bar, 6, 8)
        ],
        [1440, 1440, 2880]
    );
    // 12/8: four dotted quarters.
    assert_eq!(
        [t(FillLength::Beat, 12, 8), t(FillLength::Half, 12, 8)],
        [1440, 2880]
    );
    assert_eq!(FillLength::of(Ticks(1920), m(4, 4)), Some(FillLength::Half));
}

#[test]
fn swing_delays_the_off_steps_by_the_mpc_rule() {
    let f = Feel::Swing {
        on: SwingOn::Sixteenths,
        percent: 66,
    };
    // ADR 0069's arithmetic: 66 % of 16ths puts the off-step 77 ticks late.
    assert_eq!(f.swing_delay(), 76);
    assert_eq!(
        Feel::Swing {
            on: SwingOn::Eighths,
            percent: 50
        }
        .swing_delay(),
        0
    );
    assert_eq!(Feel::Straight.swing_delay(), 0);
}

#[test]
fn glyphs_write_their_velocities_and_back() {
    for c in "gsmxX!".chars() {
        let v = glyph_velocity(c).unwrap();
        assert_eq!(velocity_glyph(v), Some(c));
    }
    assert_eq!(glyph_velocity('9'), Some(127));
    assert_eq!(glyph_velocity('1'), Some(14));
    assert_eq!(glyph_velocity('-'), None);
}

#[test]
fn the_text_format_reads_grids_feel_and_hit_lines() {
    let f = text::parse(SAMPLE, "").unwrap();
    assert!(f.cc0);
    assert_eq!(f.grooves.len(), 2);
    let g = &f.grooves[0];
    assert_eq!(g.id, "test/a");
    assert_eq!(g.name, "Swung sixteenths");
    assert_eq!(g.meta.kind, SectionKind::Verse);
    assert_eq!(g.length, Ticks(3840));
    assert_eq!(g.meta.tempo, TempoRange { min: 80, max: 120 });
    let hats: Vec<&Hit> = g
        .hits
        .iter()
        .filter(|h| h.role == Role::HatClosed)
        .collect();
    assert_eq!(hats.len(), 16);
    // Off sixteenths swung (60 %: 48 ticks), on-steps not.
    for h in &hats {
        let off = h.at.0 % 480 == 240;
        assert_eq!(h.shift, if off { 48 } else { 0 }, "{h:?}");
        assert_eq!(h.velocity, 95);
    }
    // The row's shift: a laid-back snare.
    let sn: Vec<&Hit> = g.hits.iter().filter(|h| h.role == Role::Snare).collect();
    assert_eq!(
        sn.iter()
            .map(|h| (h.at.0, h.shift, h.velocity))
            .collect::<Vec<_>>(),
        [(960, 6, 115), (2880, 6, 115)]
    );
    // A hit line is exact: no swing added.
    let o = g.hits.iter().find(|h| h.role == Role::HatOpen).unwrap();
    assert_eq!((o.at.0, o.shift, o.velocity), (3 * 960 + 720, -5, 77));
    // Sorted by time.
    assert!(g.hits.windows(2).all(|w| w[0].time() <= w[1].time()));
    let fill = &f.grooves[1];
    assert!(fill.is_fill());
    assert_eq!(fill.fill_length(), Some(FillLength::Beat));
    assert_eq!(
        fill.hits.iter().map(|h| h.at.0).collect::<Vec<_>>(),
        [0, 240, 480, 720]
    );
}

#[test]
fn the_text_format_refuses_what_it_cannot_read() {
    let base = "style s\nmeter 4/4\nfeel straight\ntempo 80-120\ngroove a\nkind verse\nintensity 2\nbars 1\ntags t\n";
    for (bad, why) in [
        ("kick |x--x--x|\n", "7 steps do not divide"),
        ("kick |x-------|x-------|\n", "2 segments"),
        ("kick x-------\n", "start with |"),
        ("bongo.huge |x---|\n", "no drum role"),
        ("kick |x--q|\n", "no step"),
        ("hit 2:1:0 kick x\n", "past the groove"),
        ("hit 1:1:0 kick 200\n", "no velocity"),
        ("snare +900 |x---|\n", "at most a half beat"),
    ] {
        let e = text::parse(&format!("{base}{bad}"), "").unwrap_err();
        assert!(e.message.contains(why), "{bad:?} → {e}");
        assert_eq!(e.line, 10, "{bad:?}");
    }
    let e = text::parse("kind verse\n", "").unwrap_err();
    assert!(e.message.contains("before any groove"));
    let e = text::parse("style s\ngroove a\nkind verse\nbars 1\n", "").unwrap_err();
    assert!(e.message.contains("no tempo"), "{e}");
    let e = text::parse(
        &format!("{base}groove a\nkind verse\nbars 1\ntempo 80-90\n"),
        "",
    )
    .unwrap_err();
    assert!(e.message.contains("two grooves"), "{e}");
}

#[test]
fn the_human_hand_is_seeded_and_bounded() {
    let t = "style s\nmeter 4/4\nfeel straight\ntempo 80-120\nhuman 6 8\ngroove a\nkind verse\nbars 2\nhat |xxxxxxxxxxxxxxxx|xxxxxxxxxxxxxxxx|\n";
    let a = text::parse(t, "").unwrap().grooves.remove(0);
    let b = text::parse(t, "").unwrap().grooves.remove(0);
    assert_eq!(a, b, "the same text, the same hand");
    assert!(a
        .hits
        .iter()
        .all(|h| h.shift.abs() <= 6 && (87..=103).contains(&h.velocity)));
    assert!(a.hits.iter().any(|h| h.shift != 0), "a hand that moves");
    let c = text::parse(&t.replace("groove a", "groove b"), "")
        .unwrap()
        .grooves
        .remove(0);
    assert_ne!(a.hits, c.hits, "another groove, another hand");
}

#[test]
fn writing_and_reading_back_gives_the_same_grooves() {
    for (def, parsed) in crate::drumgroove_lib::parse_builtin() {
        let f = parsed.unwrap_or_else(|e| panic!("{}: {e}", def.file));
        let written = text::write(&f.grooves, &[CC0_LINE]);
        let back =
            text::parse(&written, "").unwrap_or_else(|e| panic!("{}: {e}\n{written}", def.file));
        assert!(back.cc0);
        assert_eq!(back.grooves, f.grooves, "{}", def.file);
    }
    let f = text::parse(SAMPLE, "").unwrap();
    let mut mine = f.grooves[0].clone();
    mine.id = "mine/my-beat".into();
    let back = text::parse(&text::write_saved(&mine), "mine/").unwrap();
    assert!(
        !back.cc0,
        "a saved groove is the user's: no licence written for them"
    );
    assert_eq!(back.grooves, vec![mine]);
}

#[test]
fn a_plain_groove_is_written_as_a_grid() {
    let t = "style s\nmeter 4/4\nfeel straight\ntempo 80-120\ngroove a\nkind verse\nintensity 1\nbars 1\ntags t\nkick |x---x---|\nsnare |--X-|\n";
    let g = text::parse(t, "").unwrap().grooves;
    let w = text::write(&g, &[]);
    assert!(w.contains("kick         |x---x---|"), "{w}");
    assert!(w.contains("snare        |----X---|"), "{w}");
    assert!(!w.contains("hit "), "{w}");
}

#[test]
fn general_midi_maps_every_role_and_reads_back() {
    let gm = KitMap::gm();
    for r in Role::ALL {
        assert!(gm.key(r).is_some(), "{r}");
    }
    assert_eq!(gm.figure(Role::SnareFlam), Some(Figure::Flam(38)));
    for (k, r) in [
        (36, Role::Kick),
        (38, Role::Snare),
        (42, Role::HatClosed),
        (46, Role::HatOpen),
        (44, Role::HatPedal),
        (49, Role::Crash),
        (51, Role::Ride),
        (41, Role::Tom4),
        (50, Role::Tom1),
    ] {
        assert_eq!(gm.role_of(k), Some(r), "{k}");
    }
    assert_eq!(gm.role_of(20), None);
}

#[test]
fn tympanum_s_studio_kit_takes_its_pieces_and_articulations() {
    let def = crate::inst::tympanum_kit::modelled_kit("studio").unwrap();
    let m = KitMap::tympanum(&def);
    let k = |r| m.key(r).unwrap();
    assert_eq!(
        [
            k(Role::Kick),
            k(Role::Snare),
            k(Role::SnareRim),
            k(Role::SnareCross),
            k(Role::SnareFlam)
        ],
        [36, 38, 40, 37, 91]
    );
    assert_eq!(
        [
            k(Role::HatClosed),
            k(Role::HatPedal),
            k(Role::HatOpen),
            k(Role::HatSplash)
        ],
        [42, 44, 46, 95]
    );
    // The toms by height: the two rack toms (the smaller first), then the floor toms.
    assert_eq!(
        [k(Role::Tom1), k(Role::Tom2), k(Role::Tom3), k(Role::Tom4)],
        [48, 45, 43, 41]
    );
    assert_eq!(
        [
            k(Role::Ride),
            k(Role::RideBell),
            k(Role::Crash),
            k(Role::Crash2)
        ],
        [51, 53, 49, 57]
    );
    // A drummer's stand-ins: the cowbell on the ride's bell, the clave on a cross-stick.
    assert_eq!(k(Role::Cowbell), 53);
    assert_eq!(k(Role::Claves), 37);
    assert!(
        m.key(Role::Shaker).is_none(),
        "no shaker on a drum kit: left out, and said"
    );
    assert_eq!(m.role_of(91), Some(Role::SnareFlam));
}

#[test]
fn a_track_s_own_drum_names_are_read() {
    let names: Vec<(u8, String)> = [
        (60, "Kick 1"),
        (61, "Snare"),
        (62, "Closed Hat"),
        (63, "Open Hat"),
        (64, "Tom Low"),
        (65, "Tom High"),
        (66, "Crash"),
        (67, "Cowbell"),
        (68, "Ride Bell"),
        (69, "Palmas"),
    ]
    .into_iter()
    .map(|(k, n)| (k, n.to_string()))
    .collect();
    let m = KitMap::from_names(&names);
    let k = |r| m.key(r);
    assert_eq!(k(Role::Kick), Some(60));
    assert_eq!(k(Role::Snare), Some(61));
    assert_eq!(k(Role::HatClosed), Some(62));
    assert_eq!(k(Role::HatOpen), Some(63));
    assert_eq!(k(Role::Tom1), Some(65));
    assert_eq!(k(Role::Tom4), Some(64));
    assert_eq!(k(Role::Cowbell), Some(67));
    assert_eq!(k(Role::RideBell), Some(68));
    assert_eq!(k(Role::Clap), Some(69));
    assert_eq!(k(Role::Ride), Some(68), "no ride: its bell stands in");
    // A «Rim» pad on key 37 (Pulsus's, GM's side-stick) is the cross-stick.
    let pulsus = KitMap::from_names(&[
        (36, "Kick".into()),
        (37, "Rim".into()),
        (38, "Snare".into()),
        (45, "Low tom".into()),
        (47, "Mid tom".into()),
        (50, "High tom".into()),
    ]);
    assert_eq!(pulsus.key(Role::SnareCross), Some(37));
    assert_eq!(
        pulsus.key(Role::SnareRim),
        Some(38),
        "no rimshot pad: the snare"
    );
    assert_eq!(
        [Role::Tom1, Role::Tom2, Role::Tom3, Role::Tom4].map(|r| pulsus.key(r).unwrap()),
        [50, 47, 47, 45]
    );
    assert_eq!(kit::role_of_name("Bombo"), Some(Role::Kick));
    assert_eq!(kit::role_of_name("Charles pie"), Some(Role::HatPedal));
}

#[test]
fn placement_writes_the_hits_on_the_kit_s_keys() {
    let f = text::parse(SAMPLE, "").unwrap();
    let g = &f.grooves[0];
    let p = kit::place(g, &KitMap::gm(), Ticks(7680));
    assert!(p.missing.is_empty());
    assert_eq!(p.notes.len(), g.hits.len());
    for h in &g.hits {
        assert!(
            p.notes.iter().any(|n| n.start.0 == 7680 + h.time().0
                && n.pitch == h.role.gm_key()
                && n.velocity == h.velocity),
            "{h:?}"
        );
    }
    // A note ends before its key's next stroke.
    let hats: Vec<_> = p.notes.iter().filter(|n| n.pitch == 42).collect();
    for w in hats.windows(2) {
        assert!(w[0].start + w[0].length <= w[1].start);
    }
    // A flam without its own key: a grace then the stroke.
    let t = "style s\nmeter 4/4\nfeel straight\ntempo 80-120\ngroove a\nkind fill\nlength beat\nsnare.flam |--x-|\nshaker |--x-|\n";
    let g = text::parse(t, "").unwrap().grooves.remove(0);
    let m = KitMap::from_names(&[(38, "Snare".into())]);
    assert_eq!(m.figure(Role::SnareFlam), Some(Figure::Flam(38)));
    let p = kit::place(&g, &m, Ticks(1000));
    let got: Vec<(i64, u8, u8)> = p
        .notes
        .iter()
        .map(|n| (n.start.0, n.pitch, n.velocity))
        .collect();
    assert_eq!(got, [(1000 + 480 - kit::GRACE, 38, 42), (1480, 38, 95)]);
    assert_eq!(p.missing, vec![Role::Shaker]);
}

#[test]
fn four_limbs_and_their_speed() {
    let at = |ms: f64, r: Role| (ms, r);
    // Two hands and two feet at once: fine.
    assert!(limbs_can_play(
        &[
            at(0.0, Role::Crash),
            at(0.0, Role::Snare),
            at(0.0, Role::Kick),
            at(0.0, Role::HatPedal)
        ],
        false
    )
    .is_ok());
    // Three hands at once: no.
    assert!(limbs_can_play(
        &[
            at(0.0, Role::Crash),
            at(0.0, Role::Snare),
            at(0.0, Role::Tom1)
        ],
        false
    )
    .is_err());
    // A flam takes both hands.
    assert!(limbs_can_play(&[at(0.0, Role::SnareFlam), at(0.0, Role::Ride)], false).is_err());
    // Sixteenth kicks at 180 BPM (83 ms): one foot can, 32nds (42 ms) need two.
    let kicks = |gap: f64| {
        (0..16)
            .map(|i| at(i as f64 * gap, Role::Kick))
            .collect::<Vec<_>>()
    };
    assert!(limbs_can_play(&kicks(83.3), false).is_ok());
    assert!(limbs_can_play(&kicks(41.7), false).is_err());
    assert!(limbs_can_play(&kicks(41.7), true).is_ok());
    // Double kick takes the hi-hat foot.
    let mut both = kicks(41.7);
    both.push(at(41.7 * 3.0, Role::HatPedal));
    both.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(limbs_can_play(&both, true).is_err());
    // Hats 50 ms apart: alternating hands, or one hand alone under a snare (at the speed
    // limit); 40 ms apart with a snare among them leaves one hand two strokes 40 ms apart.
    let hats = |gap: f64| {
        let mut v: Vec<(f64, Role)> = (0..32)
            .map(|i| at(i as f64 * gap, Role::HatClosed))
            .collect();
        v.push(at(gap * 10.0, Role::Snare));
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v
    };
    assert!(limbs_can_play(&hats(50.0), false).is_ok());
    assert!(limbs_can_play(&hats(40.0), false).is_err());
}

#[test]
fn the_validator_finds_what_a_drummer_could_not_play() {
    let t = "# SPDX-License-Identifier: CC0-1.0\nstyle s\nmeter 4/4\nfeel straight\ntempo 80-200\n\
groove a Three hands\nkind verse\nintensity 2\nbars 1\ntags t\ncrash |x---|\nsnare |x---|\ntom1 |x---|\n\
groove b Fill that stops early\nkind fill\nintensity 2\nlength bar\ntags t\nsnare |xxxx----|\n\
groove c\nkind chorus\nbars 1\nkick |xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx|\n";
    let f = text::parse(t, "").unwrap();
    let a = check::check_groove(&f.grooves[0]);
    assert!(a.iter().any(|m| m.contains("not playable")), "{a:?}");
    let b = check::check_groove(&f.grooves[1]);
    assert!(
        b.iter().any(|m| m.contains("stops before its last pulse")),
        "{b:?}"
    );
    let c = check::check_groove(&f.grooves[2]);
    assert!(c.iter().any(|m| m.contains("intensity")), "{c:?}");
    assert!(c.iter().any(|m| m.contains("no tags")), "{c:?}");
    assert!(
        c.iter().any(|m| m.contains("not playable")),
        "32nd kicks at 200 BPM with one foot: {c:?}"
    );
}

#[test]
fn the_whole_library_passes_the_validator() {
    let problems = check::check_builtin();
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems.join("\n")
    );
    assert!(GrooveLib::builtin().all().len() >= STYLES.len() * 11);
}

#[test]
fn song_blocks_find_grooves_by_style_and_kind_and_fills_by_length() {
    let lib = GrooveLib::builtin();
    for s in STYLES {
        let verses = lib.grooves_of(s.id, SectionKind::Verse);
        assert!(verses.len() >= 2, "{}", s.id);
        assert!(verses
            .windows(2)
            .all(|w| w[0].meta.intensity <= w[1].meta.intensity));
        assert!(verses.iter().all(|g| !g.is_fill() && g.meta.style == s.id));
        let meter = verses[0].meta.meter;
        for l in FillLength::ALL {
            let fills = lib.fills_of(s.id, meter, l.ticks(meter));
            assert!(!fills.is_empty(), "{} {}", s.id, l.id());
            assert!(fills
                .iter()
                .all(|g| g.is_fill() && g.length == l.ticks(meter)));
        }
    }
    assert!(
        lib.grooves_of("rock", SectionKind::Fill).is_empty(),
        "fills are asked for by length"
    );
    assert!(lib.get("rock/verse-a").is_some());
}

#[test]
fn the_filter_and_the_user_s_own() {
    let lib = GrooveLib::builtin();
    let f = Filter {
        style: Some("rock".into()),
        kind: Some(SectionKind::Chorus),
        ..Filter::default()
    };
    let hits = lib.search(&f);
    assert!(
        !hits.is_empty()
            && hits
                .iter()
                .all(|g| g.meta.style == "rock" && g.meta.kind == SectionKind::Chorus)
    );
    let words = Filter {
        text: "FLOOR tom".into(),
        ..Filter::default()
    };
    assert!(lib.search(&words).iter().all(|g| {
        let h = format!("{} {} {}", g.name, g.id, g.meta.tags.join(" ")).to_lowercase();
        h.contains("floor") && h.contains("tom")
    }));
    assert!(!lib.search(&words).is_empty());
    let tempo = Filter {
        tempo: Some(62.0),
        ..Filter::default()
    };
    assert!(lib.search(&tempo).iter().all(|g| g.meta.tempo.min <= 62));
    let mut mine = lib.get("rock/verse-a").unwrap().clone();
    mine.id = "mine/x".into();
    mine.meta.style = "my-style".into();
    let both = lib.with([mine.clone(), mine]);
    assert_eq!(both.all().len(), lib.all().len() + 1);
    assert_eq!(
        both.search(&Filter {
            mine: true,
            ..Filter::default()
        })
        .len(),
        1
    );
    assert_eq!(both.styles().last().map(String::as_str), Some("my-style"));
}

/// Review r46 #6: a name, a style or a tag with « #» (or any character a person can type)
/// is written so it reads back exactly — never cut as a comment.
#[test]
fn every_character_a_person_can_type_reads_back_in_names_styles_and_tags() {
    let f = text::parse(SAMPLE, "").unwrap();
    let base = f.grooves[0].clone();
    let printable: String = (' '..='~').collect();
    let names = [
        "Funk #2".to_string(),
        "#1 groove".to_string(),
        "a  #  b".to_string(),
        "100% #fav %23 %%".to_string(),
        printable.clone(),
        format!(" {printable} "),
        "Ñandú — «estribillo» 6/8 ¿sí? ¡ya! € ☺ 𝄞".to_string(),
        "tab\there".to_string(),
        "line\nbreak\rcr".to_string(),
        "\u{3000}wide space\u{3000}".to_string(),
        "|x---| kick hit 1:1:0".to_string(),
    ];
    for name in names {
        let mut g = base.clone();
        g.id = "mine/x".into();
        g.name = name.clone();
        g.meta.style = format!("st #{name}");
        g.meta.tags = vec!["#fav".into(), "a#b".into(), "100%".into(), name.clone()];
        let written = text::write_saved(&g);
        let back = text::parse(&written, "mine/")
            .unwrap_or_else(|e| panic!("{name:?}: {e}\n{written}"))
            .grooves;
        assert_eq!(back.len(), 1, "{name:?}\n{written}");
        assert_eq!(back[0].name, g.name, "{written}");
        assert_eq!(back[0].meta.style, g.meta.style, "{written}");
        assert_eq!(back[0].meta.tags, g.meta.tags, "{written}");
        assert_eq!(back[0], g, "{written}");
    }
}

/// Review r46 #7: every metre a project can hold (`SetTimeSignature`: a numerator 1 … 255,
/// a denominator 1, 2, 4, 8, 16 or 32) is written and read back.
#[test]
fn every_metre_a_project_can_hold_reads_back() {
    let f = text::parse(SAMPLE, "").unwrap();
    for d in [1u8, 2, 4, 8, 16, 32] {
        for n in 1u8..=255 {
            let meter = TimeSignature::new(n, d);
            let mut g = f.grooves[0].clone();
            g.id = "mine/m".into();
            g.meta.meter = meter;
            g.length = meter.ticks_per_bar();
            g.hits.retain(|h| h.at < g.length);
            g.hits.push(Hit {
                at: Ticks(0),
                shift: 0,
                velocity: 100,
                role: Role::Kick,
            });
            g.sort();
            let written = text::write_saved(&g);
            let back = text::parse(&written, "mine/")
                .unwrap_or_else(|e| panic!("{meter}: {e}\n{written}"));
            assert_eq!(back.grooves, vec![g], "{meter}");
        }
    }
    for bad in ["0/4", "4/3", "4/64", "256/4", "4/0", "x/4"] {
        let t = SAMPLE.replace("meter 4/4", &format!("meter {bad}"));
        assert!(text::parse(&t, "").is_err(), "{bad}");
    }
}

/// Review r46 #11: hostile lines are refused, never a panic (overflow in debug), never a
/// wrapped value accepted (a negative place in release), never a hang.
#[test]
fn hostile_lines_are_refused_without_a_panic_or_a_hang() {
    let head = "style s\nmeter 4/4\nfeel straight\ntempo 80-120\ngroove a\nkind verse\nbars 1\n";
    let fixed = [
        "hit 9000000000000000000:1:0 kick x",
        "hit 1:9000000000000000000:0 kick x",
        "hit 1:1:9000000000000000000 kick x",
        "hit 9223372036854775807:9223372036854775807:9223372036854775807 kick x",
        "hit -9223372036854775808:1:0 kick x",
        "hit 0:1:0 kick x",
        "hit 1:0:0 kick x",
        "hit 1:1:-1 kick x",
        "hit :: kick x",
        "hit 1::0 kick x",
        "hit 1:1:0 kick",
        "hit 1:1:0 kick x -9223372036854775808",
        "hit 1:1:0 kick x 9223372036854775807",
        "hit 1:1:0 kick 0",
        "hit 1:1:0 kick 128",
        "hit 1:1:0 kick 99999999999999999999",
        "kick -9223372036854775808 |x---|",
        "kick 9223372036854775807 |x---|",
        "kick ||",
        "kick |",
        "kick |x|x|",
        "human 9223372036854775807 9223372036854775807",
        "human -1 -1",
        "intensity 99999999999",
        "bars 9223372036854775807",
        "bars -1",
        "tempo 99999999-1",
        "tempo -",
        "meter 9223372036854775807/4",
        "meter /",
        "feel swing8 99999999999",
        "feel swing16",
        "length forever",
    ];
    for line in fixed {
        let t = format!("{head}{line}\n");
        let r = std::panic::catch_unwind(|| text::parse(&t, ""));
        let r = r.unwrap_or_else(|_| panic!("a panic on {line:?}"));
        if let Ok(f) = r {
            for g in &f.grooves {
                for h in &g.hits {
                    assert!(h.at.0 >= 0 && h.at < g.length, "{line:?}: {h:?}");
                }
            }
        }
    }
    // Made-up lines from pieces a hostile file uses, seeded (the same every run).
    let pieces = [
        "hit",
        "kick",
        "snare",
        "hat",
        "|",
        "||",
        "x",
        "X",
        "-",
        ":",
        "::",
        "1",
        "0",
        "-1",
        "9223372036854775807",
        "-9223372036854775808",
        "18446744073709551616",
        "255",
        "32",
        "/",
        "#",
        " #",
        "%",
        "%2",
        "%23",
        "groove",
        "kind",
        "verse",
        "fill",
        "bars",
        "length",
        "meter",
        "tempo",
        "feel",
        "swing8",
        "human",
        "tags",
        "name",
        "style",
        "é",
        "\t",
        "",
    ];
    let mut h = 0x1234_5678_9abc_def0u64;
    let mut next = || {
        h ^= h << 13;
        h ^= h >> 7;
        h ^= h << 17;
        h
    };
    let start = std::time::Instant::now();
    for _ in 0..4000 {
        let mut t = String::from(head);
        for _ in 0..(next() % 6 + 1) {
            for _ in 0..(next() % 9) {
                let p = pieces[(next() % pieces.len() as u64) as usize];
                t.push_str(p);
                if next() % 3 > 0 {
                    t.push(' ');
                }
            }
            t.push('\n');
        }
        let r = std::panic::catch_unwind(|| text::parse(&t, ""));
        assert!(r.is_ok(), "a panic on:\n{t}");
    }
    // Long rows: as many steps as a bar can hold, many times over, end promptly.
    let row = format!("kick |{}|\n", "x".repeat(3840));
    let t = format!("{head}{}", row.repeat(64));
    let r = text::parse(&t, "");
    assert!(r.is_err(), "more hits than a groove may hold");
    assert!(start.elapsed().as_secs() < 30, "no hang");
}
