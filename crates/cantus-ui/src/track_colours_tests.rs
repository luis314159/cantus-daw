//! The tracks in a theme's colours: which slot a colour stands for, and the one step.

use super::*;
use crate::kit::appearance::PRESETS;
use cantus_core::{CommandBus, Origin, Ticks};

fn own(id: &str) -> TrackColours {
    let (_, make) = PRESETS.iter().find(|(k, _)| *k == id).expect(id);
    make().track_colours().expect(id)
}

const FIVE: [&str; 5] = ["vitral", "obsidiana", "talavera", "aurora", "neon"];

/// Nine tracks: two share the first colour, one is grey, one has a colour of the user's;
/// strips and clips with and without a colour of their own.
fn song() -> Project {
    let mut p = Project::new("Song");
    for n in 0..9 {
        let mut t = p.make_track(format!("T{n}"));
        match n {
            6 => t.color = Color::rgb(0x80, 0x80, 0x80),
            7 => t.color = Color::rgb(0x20, 0xd0, 0x30),
            _ => {}
        }
        let mut plain = p.make_clip("plain", Ticks::ZERO, Ticks::beats(4));
        plain.color = None;
        let mut own = p.make_clip("own", Ticks::beats(4), Ticks::beats(4));
        own.color = Some(Color::PALETTE[(n + 3) % 8]);
        t.clips = vec![plain, own];
        p.tracks.push(t);
        let mut s = p.make_strip(format!("S{n}"));
        s.color = (n % 2 == 0).then(|| Color::PALETTE[n % 8]);
        p.strips.push(s);
    }
    p
}

/// Every colour of the program's palette and of the five themes keeps its slot, and a
/// colour two of them share is in the same slot of both.
#[test]
fn a_shipped_colour_has_one_slot() {
    let mut all = vec![("palette", Color::PALETTE)];
    all.extend(FIVE.map(|id| (id, own(id))));
    let mut slots: HashMap<(u8, u8, u8), usize> = HashMap::new();
    for (id, colours) in all {
        for (i, c) in colours.into_iter().enumerate() {
            let was = *slots.entry((c.r, c.g, c.b)).or_insert(i);
            assert_eq!(was, i, "{id}: {c:?} stands in two slots");
            assert_eq!(slot_of(c), Some(i), "{id}: {c:?}");
        }
    }
}

/// Any other colour goes by its hue, each range with its lower bound; the program's own
/// palette would find its own slots by hue too; a grey has none.
#[test]
fn another_colour_goes_by_its_hue_and_a_grey_stays() {
    for (degrees, slot) in [
        (0.0, 7),
        (5.9, 7),
        (6.0, 4),
        (42.9, 4),
        (43.0, 0),
        (83.0, 5),
        (115.0, 3),
        (170.0, 1),
        (240.9, 1),
        (241.0, 6),
        (280.0, 2),
        (331.9, 2),
        (332.0, 7),
        (359.9, 7),
    ] {
        assert_eq!(slot_of_hue(degrees), slot, "{degrees}");
    }
    for (i, c) in Color::PALETTE.into_iter().enumerate() {
        let [_, chroma, hue] = oklch(egui::Color32::from_rgb(c.r, c.g, c.b));
        assert!(chroma >= GREY, "{c:?} is no grey");
        let hue = hue.to_degrees().rem_euclid(360.0);
        assert_eq!(slot_of_hue(hue), i, "{c:?} at {hue:.1}");
    }
    for v in [0x00, 0x40, 0x80, 0xc0, 0xff] {
        assert_eq!(slot_of(Color::rgb(v, v, v)), None);
    }
}

/// The step as a user takes it: theme to theme and back is the first song; two colours
/// that were equal stay equal; a grey and a clip in its track's colour do not move; one
/// undo gives all of it back.
#[test]
fn recolouring_is_one_step_that_comes_back() {
    let first = song();
    for id in FIVE {
        let mut bus = CommandBus::new(first.clone());
        let step = recolour(bus.project(), &own(id)).expect("something moves");
        assert_eq!(step.label_key(), STEP);
        bus.execute(step, Origin::User).expect("applies");
        let now = bus.project().clone();
        assert!(recolour(&now, &own(id)).is_none(), "{id}: asked again");
        assert_eq!(now.tracks[0].color, own(id)[0], "{id}");
        assert_eq!(now.tracks[8].color, now.tracks[0].color, "{id}: a group");
        assert_eq!(now.tracks[6].color, first.tracks[6].color, "{id}: a grey");
        assert_eq!(now.tracks[7].color, own(id)[3], "{id}: the user's green");
        for (n, t) in now.tracks.iter().enumerate() {
            assert_eq!(t.clips[0].color, None, "{id}: a clip in its track's colour");
            assert_eq!(t.clips[1].color, Some(own(id)[(n + 3) % 8]), "{id}");
        }
        for (n, s) in now.strips.iter().skip(first.strips.len() - 9).enumerate() {
            assert_eq!(
                s.color,
                (n % 2 == 0).then(|| own(id)[n % 8]),
                "{id}: strip {n}"
            );
        }
        // Back to the program's palette: the first colours, but for the user's own green,
        // which is the palette's green now.
        let back = recolour(&now, &Color::PALETTE).expect("back");
        let mut p = now.clone();
        back.apply(&mut p).expect("applies");
        assert_eq!(p.tracks[7].color, Color::PALETTE[3]);
        p.tracks[7].color = first.tracks[7].color;
        assert_eq!(p, first, "{id}: there and back");
        // One undo.
        assert!(bus.undo().is_some());
        assert_eq!(bus.project(), &first, "{id}: undone");
        assert!(!bus.can_undo(), "{id}: it was one step");
    }
}

/// A colour menu's rows: the palette alone as it always was; a theme's own above it, no
/// colour twice.
#[test]
fn a_menu_offers_the_theme_s_eight_first() {
    assert_eq!(swatch_rows(&Color::PALETTE), [Color::PALETTE.to_vec()]);
    for id in FIVE {
        let rows = swatch_rows(&own(id));
        assert_eq!(rows, [own(id).to_vec(), Color::PALETTE.to_vec()], "{id}");
    }
    // Two of the palette's among a user's own: offered once, in the first row.
    let mut mine = own("aurora");
    mine[0] = Color::PALETTE[5];
    mine[7] = Color::PALETTE[2];
    let rows = swatch_rows(&mine);
    assert_eq!(rows[0], mine);
    assert_eq!(rows[1].len(), 6);
    assert!(rows[1].iter().all(|c| !mine.contains(c)));
}

/// A theme of the user's own, whose eight are no shipped theme's: asked twice, the second
/// time changes nothing.
#[test]
fn a_users_own_eight_are_kept_once_worn() {
    // Every slot a green: by hue alone each would move to the fourth.
    let mine: TrackColours = std::array::from_fn(|i| Color::rgb(0, 0x80 + 8 * i as u8, 0x20));
    let mut p = song();
    let step = recolour(&p, &mine).expect("something moves");
    step.apply(&mut p).expect("applies");
    assert!(recolour(&p, &mine).is_none());
}
