//! Impetus's editor (ADR 0056): what it paints, a band chosen in one step, the hit it draws
//! is the hit the DSP plays, the history keeps every column, and its presets.

mod support;
use cantus_core::*;
use cantus_ui::views::fx::impetus;
use cantus_ui::CantusApp;
use support::*;

/// The app with Impetus on the first track and its editor open — in its *Classic* face, the
/// cards this file was written for (round 51: the unit's own face is the one with nothing
/// chosen; `impetus_face_e2e` holds it).
fn with_impetus() -> (CantusApp, StripId, EffectId) {
    use cantus_ui::views::fx::unit_view::{face, set_view};
    set_view("impetus", face::CLASSIC);
    let mut a = app(cantus_ui::starter_project());
    let s0 = a.project().tracks[0].strip.unwrap();
    // The unit at its defaults: a neutral insert (ADR 0071).
    a.settings.insert_neutral = true;
    a.add_effect(s0, EffectKind::Transient);
    let fx = a.project().strip(s0).unwrap().effects[0].id;
    a.open_effect_editor(s0, fx);
    (a, s0, fx)
}

fn frame(a: &mut CantusApp, ctx: &egui::Context, events: Vec<egui::Event>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1400.0, 900.0),
        )),
        events,
        ..Default::default()
    };
    ctx.run_ui(input, |ui| cantus_ui::views::fx::window(a, ui.ctx()))
        .textures_delta
        .clear();
}

fn click(a: &mut CantusApp, ctx: &egui::Context, at: egui::Pos2) {
    use egui::PointerButton::Primary;
    let b = |pressed| egui::Event::PointerButton {
        pos: at,
        button: Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(a, ctx, vec![egui::Event::PointerMoved(at)]);
    frame(a, ctx, vec![b(true)]);
    frame(a, ctx, vec![b(false)]);
    frame(a, ctx, vec![]);
}

#[test]
fn the_editor_paints_its_cards() {
    let (mut a, s0, fx) = with_impetus();
    impetus::demo_setup(&mut a, s0, fx);
    cantus_ui::views::fx::demo_feed(&mut a, EffectKind::Transient);
    let text = paint_editors(&mut a, egui::vec2(1400.0, 900.0));
    let lower = text.to_lowercase();
    for want in [
        "input and gain",
        "a hit through it",
        "boost",
        "cut",
        "attack",
        "sustain",
        "speed",
        "length",
        "full",
        "highs",
        "lows",
        // The kit lays a value out as its number and its unit, the gap as spacing (not a
        // character), so the painted words read «+60%» while the readout is «+60 %».
        "+60%",
        "not a threshold",
        "no latency",
    ] {
        assert!(lower.contains(want), "missing {want:?} in {text}");
    }
}

#[test]
fn at_zero_amounts_the_display_says_the_sound_passes() {
    let (mut a, _, _) = with_impetus();
    let text = paint_editors(&mut a, egui::vec2(1400.0, 900.0));
    assert!(text.contains("the sound passes untouched"), "{text}");
}

#[test]
fn a_click_on_a_band_chooses_it_as_one_step() {
    let (mut a, s0, _) = with_impetus();
    let ctx = ctx();
    frame(&mut a, &ctx, vec![]);
    frame(&mut a, &ctx, vec![]);
    let keys = a.fx.impetus.band_keys.expect("the band keys were drawn");
    let at = egui::pos2(keys.left() + keys.width() * 0.5, keys.center().y);
    click(&mut a, &ctx, at);
    let band = a.project().strip(s0).unwrap().effects[0].spec.get("band");
    assert_eq!(band, 1.0, "highs chosen");
    a.undo();
    let band = a.project().strip(s0).unwrap().effects[0].spec.get("band");
    assert_eq!(band, 0.0, "one undo step");
}

/// The hit card is the DSP's: its output envelope is the hit run through Impetus, and the
/// attack moves it the way the knob says.
#[test]
fn the_hit_drawn_is_the_hit_played() {
    let mut spec = EffectSpec::new(EffectKind::Transient);
    spec.set("attack", 1.0);
    let s = cantus_engine::fx::impetus::settings(&spec);
    let (input, output) = impetus::hit_response(&s, 48_000.0);
    assert_eq!(input.len(), impetus::HIT_POINTS);
    // Run the DSP by hand on the same hit and compare a point in the onset.
    let mut d = cantus_dsp::impetus::Impetus::new(48_000.0);
    d.set(&s);
    d.reset();
    let n = (impetus::HIT_MS * 0.001 * 48_000.0) as usize;
    let x: Vec<f32> = (0..n).map(|i| impetus::hit_sample(i, 48_000.0)).collect();
    let (mut l, mut r) = (x.clone(), x.clone());
    d.process(&mut l, &mut r, None);
    let bin = n / impetus::HIT_POINTS;
    let at = (0.045 * 48_000.0) as usize / bin;
    let peak = l[at * bin..(at + 1) * bin]
        .iter()
        .fold(0f32, |m, v| m.max(v.abs()));
    assert_eq!(output[at], cantus_dsp::dynfx_follow::to_db(peak));
    assert!(output[at] > input[at] + 3.0, "the onset is lifted");
}

/// The two knobs' test hit (round 51, polish) is the unit's own: the same level through the
/// real unit, sample by sample, is what the glass draws, and its gain is the detector's under
/// the unit's law. Output, the band and Δ are left out of it, as the picture says.
#[test]
fn the_strike_on_the_glass_is_the_units_own_sample_by_sample() {
    use cantus_dsp::dynfx_transient::{Diff, DiffTimes};
    use cantus_ui::views::fx::impetus::knobs::hit::{self, Hit};
    for (attack, sustain, speed_ms, length_ms) in [
        (0.6, -0.4, 10.0, 220.0),
        (-1.0, 1.0, 1.0, 1_000.0),
        (-0.35, 0.5, 50.0, 20.0),
        (0.0, 0.0, 15.0, 250.0),
    ] {
        let asked = cantus_dsp::impetus::ImpetusSettings {
            attack,
            sustain,
            speed_ms,
            length_ms,
            ..Default::default()
        };
        let mut drawn = Hit::default();
        drawn.follow(&cantus_dsp::impetus::ImpetusSettings {
            band: cantus_dsp::impetus::Band::Lows,
            out_db: -9.0,
            delta: true,
            ..asked
        });
        let x: Vec<f32> = (0..hit::HIT_LEN).map(hit::level).collect();
        assert_eq!(x[0], 0.0, "it starts from silence");
        let mut unit = cantus_dsp::impetus::Impetus::new(hit::HIT_RATE);
        unit.set(&asked);
        unit.reset();
        let (mut l, mut r) = (x.clone(), x.clone());
        unit.process(&mut l, &mut r, None);
        let times = DiffTimes::new(speed_ms, length_ms, hit::HIT_RATE);
        let mut diff = Diff::default();
        let gain: Vec<f32> = x
            .iter()
            .map(|v| {
                let (onset, tail) = diff.run(*v, &times);
                cantus_dsp::impetus::gain_db(attack, sustain, onset, tail)
            })
            .collect();
        for k in 0..hit::POINTS {
            let i = hit::sample_of(k);
            assert_eq!(drawn.level[k], x[i], "point {k}");
            assert_eq!(drawn.shaped[k], l[i], "point {k}: the unit plays another");
            assert_eq!(drawn.gain[k], gain[i.max(2)], "point {k}: its gain");
        }
        let peak = |v: &[f32]| v.iter().fold(0.0f32, |a, v| a.max(*v));
        let rise = 20.0 * (peak(&l) / peak(&x)).log10();
        assert!((drawn.rise - rise).abs() < 1e-3, "{} of {rise}", drawn.rise);
    }
}

/// The history takes every column the audio made, however rarely the editor looks.
#[test]
fn the_history_keeps_every_column() {
    let mut h = impetus::History::new(1_000);
    let mut d = cantus_dsp::impetus::Impetus::new(48_000.0);
    d.reset();
    let mut t = [0f32; 64];
    let (mut l, mut r) = (vec![0.1f32; 700], vec![0.1f32; 700]);
    for blk in 0..100 {
        d.process(&mut l, &mut r, None);
        if blk % 5 == 4 {
            d.telemetry(&mut t);
            h.update(&t);
        }
    }
    assert_eq!(h.len(), 100 * 700 / 512);
}

#[test]
fn every_factory_preset_names_real_keys_and_is_in_both_languages() {
    for (label, values) in cantus_ui::views::fx::factory_presets(cantus_core::EffectKind::Transient)
    {
        for (k, _) in *values {
            assert!(
                EffectKind::Transient.param(k).is_some(),
                "{label}: no parameter {k}"
            );
        }
        for lang in [cantus_ui::i18n::Locale::En, cantus_ui::i18n::Locale::Es] {
            cantus_ui::i18n::set_thread_locale(lang);
            assert_ne!(cantus_ui::i18n::t(label), *label, "{label} in {lang:?}");
        }
        let mut spec = EffectSpec::new(EffectKind::Transient);
        for (k, v) in *values {
            spec.set(k, *v);
        }
        assert!(
            spec.get("attack") != 0.0 || spec.get("sustain") != 0.0,
            "{label} does something"
        );
    }
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
}

/// No word is cut short, in either language, with the editor fed as when it plays.
#[test]
fn no_word_is_cut_in_either_language() {
    for lang in [cantus_ui::i18n::Locale::En, cantus_ui::i18n::Locale::Es] {
        cantus_ui::i18n::set_thread_locale(lang);
        let (mut a, s0, fx) = with_impetus();
        impetus::demo_setup(&mut a, s0, fx);
        cantus_ui::views::fx::demo_feed(&mut a, EffectKind::Transient);
        let text = paint_editors(&mut a, egui::vec2(1400.0, 900.0));
        assert!(!text.contains('\u{2026}'), "{lang:?}: {text}");
    }
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
}

/// Review 1: the key is chosen in Impetus's own editor, as in every keyed editor: the field
/// opens on the desk's strips, and choosing one routes the sidechain, as one undo step.
#[test]
fn the_key_is_chosen_in_the_editor() {
    let (mut a, s0, fx) = with_impetus();
    let ctx = ctx();
    frame(&mut a, &ctx, vec![]);
    frame(&mut a, &ctx, vec![]);
    let field = a.fx.impetus.key_field.expect("the key's field was drawn");
    click(&mut a, &ctx, field.center());
    // The list: its own signal first, then the other strips; the second row is a strip.
    // Under the field, or above it when it fits there and not under it (review 2 of round
    // 40, R2-B6: a list never runs off the window).
    let mut chosen = None;
    let spots = [1.5f32, 2.5, 3.5]
        .into_iter()
        .map(|dy| field.bottom() + 24.0 * dy - 12.0)
        .chain([1.5f32, 2.5, 3.5].map(|dy| field.top() - 24.0 * dy + 12.0));
    for y in spots {
        let at = egui::pos2(field.left() + 30.0, y);
        click(&mut a, &ctx, at);
        chosen = a.project().effect(s0, fx).and_then(|e| e.sidechain);
        if chosen.is_some() {
            break;
        }
        click(&mut a, &ctx, field.center());
    }
    let key = chosen.unwrap_or_else(|| {
        panic!(
            "a strip chosen from the list (field {field:?}, {} strips)",
            a.project().strips.len()
        )
    });
    assert_ne!(key, s0);
    a.undo();
    assert_eq!(
        a.project().effect(s0, fx).unwrap().sidechain,
        None,
        "one undo step"
    );
}

/// The key field names the choice as its list does (review 2: closed it read the host's
/// "Su propia entrada", its checked row "Su propia señal").
#[test]
fn the_key_field_reads_as_its_list() {
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::Es);
    let (mut a, _, _) = with_impetus();
    let text = paint_editors(&mut a, egui::vec2(1400.0, 900.0));
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    assert!(text.contains("Su propia señal"), "{text}");
    assert!(!text.contains("Su propia entrada"), "{text}");
}

/// The signed share is written with its unit apart (round 51: «+60%» was glued on Impetus's
/// heroes), so the kit's unit gap and ink apply to it as to every other value.
#[test]
fn a_signed_share_keeps_its_unit_apart() {
    let say = |v: f32| {
        let mut b = String::new();
        cantus_ui::views::fx::dynfx::signed_pct(v, &mut b);
        b
    };
    assert_eq!(say(0.6), "+60 %");
    assert_eq!(say(-0.35), "\u{2212}35 %");
    assert_eq!(say(0.0), "0 %");
}
