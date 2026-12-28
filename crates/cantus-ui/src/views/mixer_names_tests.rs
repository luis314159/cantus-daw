//! An insert's name on every width a strip has: whole, in both languages and every face of the
//! themes, measured as it is painted.

use super::super::desk::short_name;
use super::super::look::{self, W};
use super::super::width::Step;
use super::*;
use crate::i18n::{set_thread_locale, Locale};
use crate::kit::system::Face;
use cantus_core::{EffectKind, StripId};

/// Inserts called `kinds`, each (kind, unit, short word).
fn inserts(kinds: &[(&str, &str, &str)]) -> Vec<Insert> {
    kinds
        .iter()
        .map(|(kind, unit, short)| Insert {
            kind: kind.to_string(),
            unit: unit.to_string(),
            short: short.to_string(),
            on: true,
            keyed: false,
            family: crate::kit::Function::Tone,
            key_src: None,
        })
        .collect()
}

/// A letter a point wide.
fn letters(s: &str) -> f32 {
    s.chars().count() as f32
}

#[test]
fn what_follows_the_name_goes_whole_and_the_last_first() {
    let list = inserts(&[
        ("EQ", "Aequalis", ""),
        ("Multi", "Multiplex", ""),
        ("Stereo", "Latitudo", ""),
        ("Max", "Culmen", ""),
    ]);
    let mut out = String::new();
    for (room, want) in [
        (30.0, "EQ · Multi · Stereo · Max"),
        (24.0, "EQ · Multi · Stereo"),
        (18.0, "EQ · Multi"),
        (9.0, "EQ"),
        (2.0, "EQ"),
    ] {
        line(&list, room, &mut out, letters);
        assert_eq!(out, want, "in {room}");
    }
    // One that does not play is not on the line; none, no line.
    let mut list = list;
    list[0].on = false;
    line(&list, 30.0, &mut out, letters);
    assert_eq!(out, "Multi · Stereo · Max");
    list.iter_mut().for_each(|i| i.on = false);
    line(&list, 30.0, &mut out, letters);
    assert_eq!(out, "");
}

#[test]
fn a_kind_too_long_gives_its_place_to_the_unit_and_then_to_the_short_word() {
    let list = inserts(&[("Reference", "Comparatio", "Ref"), ("EQ", "Aequalis", "")]);
    let mut out = String::new();
    for (room, want) in [
        (14.0, "Reference · EQ"),
        (13.0, "Reference"),
        (8.0, "Ref · EQ"),
        (4.0, "Ref"),
    ] {
        line(&list, room, &mut out, letters);
        assert_eq!(out, want, "in {room}");
    }
    let forms = list[0].forms(false);
    // The key goes after the strip it listens to, and both before the name.
    assert_eq!(row(&forms, 18.0, &[4.0, 5.0], letters), ("Reference", 2));
    assert_eq!(row(&forms, 13.0, &[4.0, 9.0], letters), ("Reference", 1));
    assert_eq!(
        row(&["Vinculum", ""], 9.0, &[4.0], letters),
        ("Vinculum", 0)
    );
    // A plug-in's name too long even alone: the first form, cut where it is painted.
    assert_eq!(
        row(&["A very long plug-in", ""], 9.0, &[4.0], letters),
        ("A very long plug-in", 1)
    );
}

#[test]
fn a_return_s_mark_goes_before_its_name_is_cut() {
    let mark = Some(14.0);
    assert_eq!(head_room(19.0, 15.0, 60.0, mark, 26.0), (19.0, true));
    assert_eq!(head_room(19.0, 15.0, 60.0, mark, 30.0), (15.0, true));
    assert_eq!(head_room(19.0, 15.0, 60.0, mark, 40.0), (19.0, false));
    assert_eq!(head_room(19.0, 15.0, 60.0, mark, 43.0), (15.0, false));
    assert_eq!(head_room(19.0, 15.0, 60.0, None, 40.0), (19.0, false));
    // Too long for all of it: every point the head has.
    assert_eq!(head_room(19.0, 15.0, 60.0, mark, 90.0), (15.0, false));
}

/// The column the inserts are listed in on a strip at `step`.
fn column(step: Step) -> f32 {
    if step.beside() {
        step.pitch() - step.core() - 5.0
    } else {
        step.pitch()
    }
}

#[test]
fn every_insert_s_name_is_whole_from_the_narrowest_strip_to_the_widest() {
    let mut cut = Vec::new();
    let mut stood_in = std::collections::BTreeSet::new();
    for face in Face::ALL {
        crate::kit::system::set_face(face);
        let ctx = egui::Context::default();
        crate::design::install_fonts(&ctx);
        crate::design::install_style(&ctx);
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        let s = crate::kit::Style::current();
        let at = |size: f32| {
            let (ctx, s) = (&ctx, &s);
            move |w: &str| look::width_of(ctx, s, w, size, W::Regular)
        };
        for locale in [Locale::En, Locale::Es] {
            set_thread_locale(locale);
            let mut p = cantus_core::Project::new("Names");
            for kind in EffectKind::ALL {
                use EffectKind::*;
                // Fragor's five circuits stand on the board alone; a plug-in names itself.
                if matches!(
                    kind,
                    External
                        | FragorOverdrive
                        | FragorOpAmp
                        | FragorSilicon
                        | FragorFuzz
                        | FragorMuff
                ) {
                    continue;
                }
                let slot = p.make_effect(kind);
                let ins = &super::super::desk::inserts_of(&p, std::slice::from_ref(&slot))[0];
                assert_eq!(ins.kind, short_name(&slot));
                for step in [
                    Step::Wide,
                    Step::WideRoomy,
                    Step::Large,
                    Step::Beside,
                    Step::BesideRoomy,
                ] {
                    let who = format!("{face:?} {locale:?} {step:?} {}", ins.kind);
                    let (room, key) = listed(column(step), step.beside());
                    let forms = ins.forms(step == Step::Large || step.roomy() || step.beside());
                    for extras in [&[][..], &[key][..], &[key, 40.0][..]] {
                        let (name, kept) = row(&forms, room, extras, at(11.0));
                        let w = at(11.0)(name) + extras[..kept].iter().sum::<f32>();
                        if w > room {
                            cut.push(format!("{who}: {name} takes {w:.1} of {room}"));
                        }
                        if step == Step::Wide && kept == 0 && extras.is_empty() && name != ins.kind
                        {
                            stood_in.insert(format!("{locale:?} {} → {name}", ins.kind));
                        }
                    }
                    if !step.beside() && step != Step::Large {
                        let mut out = String::new();
                        let list = [ins.clone(), ins.clone()];
                        line(&list, folded(step.pitch()), &mut out, at(10.0));
                        let w = at(10.0)(&out);
                        if w > folded(step.pitch()) {
                            cut.push(format!("{who}, folded: {out} takes {w:.1}"));
                        }
                    }
                }
            }
        }
    }
    set_thread_locale(Locale::En);
    crate::kit::system::set_face(Face::ALL[0]);
    for s in &stood_in {
        eprintln!("on a 62-pt strip, in some face: {s}");
    }
    assert!(cut.is_empty(), "{} cut:\n{}", cut.len(), cut.join("\n"));
}

#[test]
fn the_tip_has_the_whole_chain_and_what_keys_it() {
    set_thread_locale(Locale::En);
    let mut p = cantus_core::Project::new("Tip");
    let kick = p.make_strip("Kick");
    let id: StripId = kick.id;
    p.strips.push(kick);
    let mut list = inserts(&[("Comp", "Comprimo", ""), ("Bus compressor", "Vinculum", "")]);
    list[0].key_src = p.strip_index(id);
    list[1].on = false;
    assert_eq!(full(&p, &list), "Comp ← Kick · Bus compressor");
    assert_eq!(full(&p, &[]), "");
}
