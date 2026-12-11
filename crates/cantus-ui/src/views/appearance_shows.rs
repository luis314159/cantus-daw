//! The live previews of Settings ▸ Appearance's look rows (round 45, `looks`, ADR 0177 §7):
//! each a small render of the element under one choice, in the theme showing now, painted
//! by the element's own painter where one can be called on its own (a strip head's colour,
//! the insert row's knob, a device's title bar, Culmen's LED ring, Nitor's hero, the
//! clock's glass and segments, a clip's body) and otherwise drawn as the element is drawn,
//! in small (a value bar, an M key, the mixer's dock). Each painter takes the choice, sets
//! it for the painter on this thread while it draws (`owner_look_more::with`,
//! `owner_look::with_*`), and puts back what was there.

use super::mixer::head;
use super::mixer::look::Pal;
use super::owner_look_more::{self as more, MoreLooks};
use crate::kit::color::{ensure_contrast, mix, with_alpha};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{with_brush, Brush, Fill, State, Style};
use egui::{pos2, vec2, Align2, Color32, Painter, Pos2, Rect};

/// The demo's strips: a name and its colour (the demo song's Kick, Hats, Chords, Bass).
const STRIPS: [(&str, [u8; 3]); 4] = [
    ("Kick", [196, 64, 72]),
    ("Hats", [176, 150, 70]),
    ("Chords", [60, 140, 190]),
    ("Bass", [120, 96, 200]),
];

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Words in `r`, `role`, aligned.
fn say(b: &mut Brush, s: &Style, r: Rect, words: &str, role: Role, ink: Color32, align: Align2) {
    let _ = text::paint(
        b,
        r,
        &Text::new(words, role, ink)
            .align(align)
            .policy(Policy::Elide(Elide::End)),
        s.tk(),
    );
}

/// Run `f` with round 45's choices edited by `edit` on this thread.
fn with_more<R>(edit: impl FnOnce(&mut MoreLooks), f: impl FnOnce() -> R) -> R {
    more::with_edit(edit, f)
}

// ---- the mixer -------------------------------------------------------------------------

/// r46:input-well - three strips' heads (an armed vocal on In 1, a synth, a free strip) and,
/// under `InputWell::Shown`, the input well under each head, painted by the desk's own
/// painter (`input_well::row::paint_well`; ADR 0176 §5).
pub fn input_well(p: &Painter, r: Rect, s: &Style, choice: more::InputWell) {
    use crate::views::input_well::row::{paint_well, WellFace, WELL_ROW};
    let words = [
        (
            "Vox",
            [70u8, 160, 110],
            crate::i18n::t("rec.in") + " 1",
            false,
            true,
        ),
        (
            "Synth",
            [120, 96, 200],
            crate::i18n::t("input_well.instrument"),
            true,
            false,
        ),
        (
            "3",
            [90, 96, 104],
            crate::i18n::t("input_well.add"),
            true,
            false,
        ),
    ];
    with_brush(p, |b| {
        let pal = Pal::of(s);
        let k = s.k;
        b.rect(r, Fill::Solid(pal.base));
        let w = r.width() / words.len() as f32;
        for (i, (name, c, text, quiet, armed)) in words.iter().enumerate() {
            let x = r.left() + i as f32 * w;
            let body = Rect::from_min_max(pos2(x, r.top()), pos2(x + w - 1.0, r.bottom()));
            b.rect(body, Fill::Solid(pal.surface));
            let tile = if i == 2 {
                pal.surface
            } else {
                with_more(
                    |m| m.strip_head = more::StripHead::Equal,
                    || head::tile_colour(&pal, rgb(*c), false, false),
                )
            };
            let tr = Rect::from_min_size(body.min, vec2(body.width(), 30.0 * k));
            b.rect(tr, Fill::Solid(tile));
            say(
                b,
                s,
                Rect::from_min_size(body.min, vec2(body.width(), 13.0 * k)),
                &format!("{}", i + 1),
                Role::Micro,
                ensure_contrast(pal.ink2, tile, 4.5),
                Align2::CENTER_CENTER,
            );
            if i < 2 {
                say(
                    b,
                    s,
                    Rect::from_min_max(pos2(tr.left(), tr.top() + 13.0 * k), tr.max),
                    name,
                    Role::Label,
                    ensure_contrast(pal.ink1, tile, 4.5),
                    Align2::CENTER_CENTER,
                );
            }
            if choice == more::InputWell::Shown {
                let row = Rect::from_min_size(
                    pos2(body.left(), tr.bottom() + 2.0 * k),
                    vec2(body.width(), WELL_ROW * k),
                );
                let face = WellFace {
                    text: text.clone(),
                    short: if i == 2 { "+".into() } else { text.clone() },
                    quiet: *quiet,
                    armable: i == 0,
                    armed: *armed,
                    level: if *armed { 0.72 } else { 0.0 },
                };
                paint_well(b, s, row, &face, (false, false));
            }
        }
    });
}

/// Four strips' heads (number and name) under `choice`, their bodies under them.
pub fn heads(p: &Painter, r: Rect, s: &Style, choice: more::StripHead) {
    with_more(
        |m| m.strip_head = choice,
        || {
            with_brush(p, |b| {
                let pal = Pal::of(s);
                let k = s.k;
                b.rect(r, Fill::Solid(pal.base));
                let w = r.width() / STRIPS.len() as f32;
                for (i, (name, c)) in STRIPS.iter().enumerate() {
                    let x = r.left() + i as f32 * w;
                    let body = Rect::from_min_max(pos2(x, r.top()), pos2(x + w - 1.0, r.bottom()));
                    b.rect(body, Fill::Solid(pal.surface));
                    let selected = i == 2;
                    if choice == more::StripHead::Bright {
                        // r48:desk — the bright band, the number and the name on it.
                        let (band, ink) = head::bright_band(s, rgb(*c));
                        let br = Rect::from_min_size(body.min, vec2(body.width(), 18.0 * k));
                        b.rect(br, Fill::Solid(band));
                        let num = br.with_min_x(br.left() + 3.0 * k);
                        say(
                            b,
                            s,
                            num,
                            &format!("{}", i + 1),
                            Role::Micro,
                            ink,
                            Align2::LEFT_CENTER,
                        );
                        let nr = Rect::from_min_max(
                            pos2(br.left() + 13.0 * k, br.top()),
                            pos2(br.right() - 2.0 * k, br.bottom()),
                        );
                        say(b, s, nr, name, Role::Label, ink, Align2::LEFT_CENTER);
                        b.vline(
                            x + w * 0.5,
                            body.top() + 28.0 * k,
                            body.bottom(),
                            2.0 * k,
                            pal.groove,
                        );
                        continue;
                    }
                    let tile = head::tile_colour(&pal, rgb(*c), selected, false);
                    let band = head::name_off_tile();
                    let tile_h = if band { 13.0 * k } else { 30.0 * k };
                    let tr = Rect::from_min_size(body.min, vec2(body.width(), tile_h));
                    b.rect(tr, Fill::Solid(tile));
                    let num = Rect::from_min_size(body.min, vec2(body.width(), 13.0 * k));
                    say(
                        b,
                        s,
                        num,
                        &format!("{}", i + 1),
                        Role::Micro,
                        ensure_contrast(pal.ink2, tile, 4.5),
                        Align2::CENTER_CENTER,
                    );
                    let nr = Rect::from_min_size(
                        pos2(body.left() + 2.0 * k, body.top() + 13.0 * k),
                        vec2(body.width() - 4.0 * k, 16.0 * k),
                    );
                    let ground = if band { pal.surface } else { tile };
                    say(
                        b,
                        s,
                        nr,
                        name,
                        Role::Label,
                        ensure_contrast(pal.ink1, ground, 4.5),
                        Align2::CENTER_CENTER,
                    );
                    // The body under the head: two insert lines and a fader's groove.
                    for j in 0..2 {
                        let y = body.top() + (36.0 + 6.0 * j as f32) * k;
                        b.hline(x + 6.0 * k, x + w * 0.6, y, k, with_alpha(pal.ink3, 0.5));
                    }
                    b.vline(
                        x + w * 0.5,
                        body.top() + 48.0 * k,
                        body.bottom(),
                        2.0 * k,
                        pal.groove,
                    );
                }
            })
        },
    );
}

/// r48:desk — *Track colour* at `level` (ADR 0184; the owner's board «Apariencia · filas del
/// escritorio»): two mixer strips, a track's header and a rack row's key, in the theme's
/// source and space colours.
pub fn track_colour(p: &Painter, r: Rect, s: &Style, level: crate::kit::desk_tokens::TrackColour) {
    use crate::kit::desk_tokens::{self, Touch};
    with_brush(p, |b| {
        let (t, k) = (&s.t, s.k);
        let d = desk_tokens::of(t);
        let at = |x: f32, y: f32, w: f32, h: f32| {
            Rect::from_min_size(r.min + vec2(x, y) * k, vec2(w, h) * k)
        };
        b.rect(r, Fill::Solid(t.panel));
        let h = r.height() / k;
        for (i, hue) in [t.hue_source, t.hue_space].into_iter().enumerate() {
            let x = 1.0 + 25.0 * i as f32;
            let f = d.face(Some(hue), level, Touch::Rest);
            b.rect(at(x, 0.0, 24.0, h), Fill::Solid(f.fill));
            b.rect(at(x, 0.0, 24.0, 8.0), Fill::Solid(d.band(hue).0));
            b.rect(at(x + 8.0, 16.0, 2.0, h - 21.0), Fill::Solid(d.groove));
            let pal = Pal::of(s);
            let cap = mix(pal.edge, pal.metal[2], 0.34);
            b.rrect(at(x + 4.0, 31.0, 10.0, 5.0), k, Fill::Solid(cap));
        }
        // The header.
        let f = d.face(Some(t.hue_source), level, Touch::Rest);
        let w = r.width() / k - 54.0;
        b.rect(at(54.0, 0.0, w, 27.0), Fill::Solid(f.fill));
        b.rect(at(54.0, 0.0, 2.0, 27.0), Fill::Solid(t.hue_source));
        b.rrect(
            at(60.0, 8.0, 34.0, 4.0),
            k,
            Fill::Solid(with_alpha(f.text, 0.85)),
        );
        b.rrect(at(60.0, 15.0, 24.0, 3.0), k, Fill::Solid(f.ink));
        // The rack's key and its steps.
        let key = d.key(t.hue_space, level, false, false);
        let kr = at(54.0, 33.0, 46.0, 20.0);
        b.rrect(kr, 2.0 * k, Fill::Solid(key.top));
        b.rect(
            Rect::from_min_max(pos2(kr.left() + k, kr.bottom() - k), kr.max - vec2(k, 0.0)),
            Fill::Solid(key.foot),
        );
        b.rrect(at(59.0, 41.0, 26.0, 4.0), k, Fill::Solid(key.ink));
        for (i, lit) in [true, false, false, true].into_iter().enumerate() {
            let c = if lit { d.step_lit } else { t.step_odd };
            b.rrect(
                at(106.0 + 11.0 * i as f32, 35.0, 9.0, 16.0),
                k,
                Fill::Solid(c),
            );
        }
    });
}

/// r48:desk — the desk's unused strips under `choice`: shown, quiet, or folded into one.
pub fn empty_strips(p: &Painter, r: Rect, s: &Style, choice: super::owner_look_desk::EmptyStrips) {
    use super::owner_look_desk::EmptyStrips;
    use crate::kit::desk_tokens::{self, Touch};
    with_brush(p, |b| {
        let (t, k) = (&s.t, s.k);
        let d = desk_tokens::of(t);
        b.rect(r, Fill::Solid(t.panel));
        let w = r.width() / 7.0;
        let shown = match choice {
            EmptyStrips::Show => 7,
            EmptyStrips::Fold => 4,
        };
        for i in 0..shown {
            let sr = Rect::from_min_size(
                pos2(r.left() + i as f32 * w, r.top()),
                vec2(w - k, r.height()),
            );
            let used = i < 3;
            let hue = [t.hue_source, t.hue_tone, t.hue_space][i.min(2)];
            let f = d.face(
                used.then_some(hue),
                desk_tokens::track_colour(),
                Touch::Rest,
            );
            b.rect(sr, Fill::Solid(f.fill));
            let head = Rect::from_min_size(sr.min, vec2(sr.width(), 11.0 * k));
            if used {
                let (band, ink) = d.band(hue);
                b.rect(head, Fill::Solid(band));
                let n = format!("{}", i + 1);
                say(b, s, head, &n, Role::Micro, ink, Align2::CENTER_CENTER);
                b.rect(
                    Rect::from_min_size(
                        pos2(sr.center().x - k, sr.top() + 20.0 * k),
                        vec2(2.0 * k, sr.height() - 26.0 * k),
                    ),
                    Fill::Solid(d.groove),
                );
            } else if choice == EmptyStrips::Show {
                let n = format!("{}", i + 1);
                say(b, s, head, &n, Role::Micro, f.quiet, Align2::CENTER_CENTER);
            } else {
                let key = Rect::from_min_size(
                    pos2(sr.left() + 2.0 * k, sr.top() + 14.0 * k),
                    vec2(sr.width() - 4.0 * k, 18.0 * k),
                );
                b.rrect_stroke(key, 2.0 * k, k, t.edge);
                say(b, s, key, "+4", Role::Micro, f.ink, Align2::CENTER_CENTER);
            }
        }
    });
}

/// Two strips' heads with their icons under `choice`: Kick, whose track has no icon of
/// the user's (its type's, the drums, under *The track's icon*), and Vox, whose track
/// wears a chosen microphone.
pub fn icons(p: &Painter, r: Rect, s: &Style, choice: more::StripIcons) {
    let pal = Pal::of(s);
    let k = s.k;
    let w = r.width() / 2.0;
    let mut kinds = Vec::new();
    with_brush(p, |b| {
        b.rect(r, Fill::Solid(pal.base));
        for (i, (name, c)) in [("Kick", [196u8, 64, 72]), ("Vox", [70, 160, 110])]
            .iter()
            .enumerate()
        {
            let x = r.left() + i as f32 * w;
            let body = Rect::from_min_max(pos2(x, r.top()), pos2(x + w - 1.0, r.bottom()));
            b.rect(body, Fill::Solid(pal.surface));
            let tile = with_more(
                |m| m.strip_head = more::StripHead::Equal,
                || head::tile_colour(&pal, rgb(*c), false, false),
            );
            let tr = Rect::from_min_size(body.min, vec2(body.width(), 34.0 * k));
            b.rect(tr, Fill::Solid(tile));
            let ink = ensure_contrast(pal.ink1, tile, 4.5);
            let icon = Rect::from_center_size(
                pos2(body.center().x - 22.0 * k, tr.top() + 22.0 * k),
                vec2(14.0 * k, 14.0 * k),
            );
            say(
                b,
                s,
                Rect::from_min_size(body.min, vec2(body.width(), 12.0 * k)),
                &format!("{}", i + 1),
                Role::Micro,
                ensure_contrast(pal.ink2, tile, 4.5),
                Align2::CENTER_CENTER,
            );
            let shown = match (i, choice) {
                (0, more::StripIcons::Track) => {
                    kinds.push((
                        icon,
                        ensure_contrast(mix(rgb(*c), pal.ink1, 0.35), tile, 3.0),
                    ));
                    true
                }
                (0, more::StripIcons::Chosen) => false,
                _ => {
                    if let Some(g) = crate::views::track_glyphs::by_id("mic") {
                        let main = ensure_contrast(mix(rgb(*c), pal.ink1, 0.35), tile, 3.0);
                        let inks = crate::views::track_glyphs::inks(s, main, tile);
                        crate::views::track_glyphs::paint_with(b, icon, g, &inks);
                    }
                    true
                }
            };
            let nr = Rect::from_min_max(
                pos2(
                    if shown {
                        icon.right() + 3.0 * k
                    } else {
                        body.left()
                    },
                    tr.top() + 14.0 * k,
                ),
                pos2(
                    if shown {
                        body.right() - 2.0 * k
                    } else {
                        body.right()
                    },
                    tr.top() + 30.0 * k,
                ),
            );
            say(
                b,
                s,
                nr,
                name,
                Role::Label,
                ink,
                if shown {
                    Align2::LEFT_CENTER
                } else {
                    Align2::CENTER_CENTER
                },
            );
        }
    });
    for (at, c) in kinds {
        crate::icons::paint_track_icon(p, at, cantus_core::TrackIcon::Drums, c);
    }
}

/// Two insert rows under `choice`: Comprimo at 60 % (its arc and figure), Aequalis at
/// 100 % (a silent knob).
pub fn insert_mix(p: &Painter, r: Rect, s: &Style, choice: more::InsertMix) {
    with_brush(p, |b| {
        let pal = Pal::of(s);
        let k = s.k;
        b.rect(r, Fill::Solid(pal.panel));
        let rows = [("Comprimo", 0.6f32), ("Aequalis", 1.0)];
        for (i, (unit, mixv)) in rows.iter().enumerate() {
            let row = Rect::from_min_size(
                pos2(r.left() + 3.0 * k, r.top() + 3.0 * k + i as f32 * 26.0 * k),
                vec2(r.width() - 6.0 * k, 24.0 * k),
            );
            b.rrect(row, 4.0 * k, Fill::Solid(pal.surface));
            let cy = row.center().y;
            say(
                b,
                s,
                Rect::from_min_max(
                    pos2(row.left() + 6.0 * k, row.top()),
                    pos2(row.right(), row.bottom()),
                ),
                &format!("{} {unit}", i + 1),
                Role::Label,
                pal.ink1,
                Align2::LEFT_CENTER,
            );
            let led = pos2(row.right() - 9.0 * k, cy);
            b.circle(led, 4.0 * k, Fill::Solid(with_alpha(pal.play, 0.18)));
            b.circle(led, 2.2 * k, Fill::Solid(pal.play));
            if choice == more::InsertMix::Knob {
                let kc = pos2(row.right() - 26.0 * k, cy);
                super::mixer::mixknob::paint(
                    b,
                    s,
                    kc,
                    k * 0.9,
                    *mixv,
                    State::REST,
                    pal.accent,
                    pal.surface,
                );
                let right = kc.x - 12.0 * k;
                if super::mixer::mixknob::off_full(*mixv) {
                    let mut v = String::new();
                    super::mixer::mixknob::write(&mut v, *mixv);
                    say(
                        b,
                        s,
                        Rect::from_min_max(
                            pos2(right - 40.0 * k, row.top()),
                            pos2(right, row.bottom()),
                        ),
                        &v,
                        Role::Micro,
                        pal.ink2,
                        Align2::RIGHT_CENTER,
                    );
                }
            }
        }
    });
}

// ---- the devices ------------------------------------------------------------------------

/// The right half of an effect's title bar under `choice`, drawn by the kit's own header
/// at half size, its right end at the tile's (where Calm and Full differ).
pub fn title(p: &Painter, r: Rect, s: &Style, choice: more::TitleBar) {
    use crate::kit::shell::{self, Ab, Header, Hot, Preset};
    let hs = s.scaled(s.k * 0.5);
    let w = 760.0 * hs.k;
    let h = shell::HEADER * hs.k;
    let bar = Rect::from_min_max(
        pos2(r.right() - w, r.center().y - h * 0.5),
        pos2(r.right(), r.center().y + h * 0.5),
    );
    let header = Header {
        name: "Terminus",
        context: "",
        hue: crate::kit::Function::Dynamics,
        preset: Some(Preset {
            name: "Default",
            modified: false,
            favourite: false,
            width: 0.0, // r45:integration — polish's preset-well width (0 = measured)
        }),
        ab: Some(Ab::A),
        undo: Some((true, false)),
        views: None,
        views_w: 0.0,
        bypassed: Some(false),
        help: false,
        name_w: 0.0,
        window: Some(crate::kit::window_ctl::WindowCtl {
            swap: Some("swap.tip.effect"),
            minimise: true,
            maximised: Some(false),
            close: true,
            pin: Some(false),
        }),
    };
    shell::with_quiet(choice == more::TitleBar::Calm, || {
        with_brush(p, |b| {
            let _ = shell::paint_header(b, bar, &hs, &header, Hot::None);
        });
    });
}

/// Three of Culmen's encoders (a threshold, a ratio, an attack) under `choice`: by
/// section, a size up, each in its group's colour; or the original row in one colour.
pub fn culmen(p: &Painter, r: Rect, s: &Style, choice: more::CulmenKnobs) {
    use crate::kit::knob::{KnobLook, KnobSize};
    with_brush(p, |b| {
        let k = s.k;
        b.rrect(r, 4.0 * k, Fill::Solid(s.t.deck));
        let (size, sections) = match choice {
            more::CulmenKnobs::Sections => (KnobSize::M, true),
            more::CulmenKnobs::Original => (KnobSize::S, false),
        };
        // Values off their defaults (lit from the default to the value), the third at it.
        let knobs = [(0.30f32, 0.62f32), (0.55, 0.30), (0.40, 0.40)];
        // Culmen's own face: its LED-ring encoder (`kit::skin`), its hues.
        let culmen = s.skinned(crate::kit::skin::of_effect(
            cantus_core::EffectKind::Maximizer,
        ));
        let own = culmen.hue;
        for (i, (v, d)) in knobs.iter().enumerate() {
            let c = pos2(r.left() + r.width() * (0.2 + 0.3 * i as f32), r.center().y);
            let ks = if sections {
                culmen.with_hue(crate::views::fx::maximizer::section_hue(i, &culmen))
            } else {
                culmen.with_hue(own)
            };
            crate::kit::knob::paint(b, c, &ks, State::REST, &KnobLook::new(size, *v, *d));
        }
    });
}

/// Nitor's knob on its glass under `choice`, at a third of its size.
pub fn nitor(p: &Painter, r: Rect, s: &Style, choice: more::NitorKnob) {
    let nitor = s.skinned(crate::kit::skin::of_effect(
        cantus_core::EffectKind::Enhancer,
    ));
    let s = &nitor;
    let ss = s.scaled(s.k * 0.3);
    let (ink, _, _) =
        crate::views::fx::nitor::corona::voices(&crate::views::fx::nitor::sun_style(s));
    with_brush(p, |b| {
        b.rrect(r, 4.0 * s.k, Fill::Solid(ink.ground));
        let c = r.center();
        match choice {
            more::NitorKnob::Hero => {
                let outer = r.height() * 0.46;
                let cap = outer - 20.0 * ss.k;
                crate::views::fx::nitor::hero::paint(b, &ss, c, outer, cap, 0.35, State::REST);
            }
            more::NitorKnob::Original => {
                let ks = crate::views::fx::nitor::sun_style(&s.scaled(s.k * 0.45));
                crate::kit::knob::paint(
                    b,
                    c,
                    &ks,
                    State::REST,
                    &crate::kit::knob::KnobLook::new(crate::kit::knob::KnobSize::XL, 0.35, 0.0),
                );
            }
        }
    });
}

/// A picker card under `choice`: the unit's face (`face`, its picture in the atlas, when
/// it is made) or its kind's drawing; the name band over its foot either way.
pub fn card(
    p: &Painter,
    r: Rect,
    s: &Style,
    choice: more::PickerCards,
    device: Option<&crate::picker_catalog::Device>,
    face: Option<(egui::TextureId, Rect)>,
) {
    let k = s.k;
    let pic = Rect::from_center_size(r.center(), vec2(r.height() * 1.6, r.height()));
    let named = match (choice, face) {
        (more::PickerCards::Faces, Some((tex, uv))) => {
            p.image(tex, pic, uv, Color32::WHITE);
            false
        }
        _ => {
            if let Some(d) = device {
                with_brush(p, |b| super::picker_cover::card(b, pic, s.r(6.0), s, d));
            }
            true // the drawing names the unit itself
        }
    };
    if let Some(d) = device.filter(|_| !named) {
        with_brush(p, |b| {
            let foot = Rect::from_min_max(pos2(pic.left(), pic.bottom() - 16.0 * k), pic.max);
            b.rect(foot, Fill::Solid(with_alpha(Color32::BLACK, 0.45)));
            say(
                b,
                s,
                foot.shrink2(vec2(5.0 * k, 0.0)),
                &d.name,
                Role::Label,
                Color32::WHITE,
                Align2::LEFT_CENTER,
            );
        });
    }
}

// ---- round 40's and round 44's choices -----------------------------------------------------

/// A muted strip's M key lit under `choice`, its S key beside it unlit.
pub fn mute(p: &Painter, r: Rect, s: &Style, choice: super::owner_look::MuteOn) {
    with_brush(p, |b| {
        let pal = Pal::of(s);
        let k = s.k;
        b.rect(r, Fill::Solid(pal.surface));
        let lit = match choice {
            super::owner_look::MuteOn::Colour => pal.mute_on_colour(s), // r48:desk
            super::owner_look::MuteOn::Grey => {
                if pal.dark {
                    pal.ink2
                } else {
                    pal.ink3
                }
            }
        };
        let on_ink = if s.t.dark { s.t.ink } else { s.t.light };
        for (i, (letter, fill)) in [("M", Some(lit)), ("S", None)].iter().enumerate() {
            let key = Rect::from_center_size(
                pos2(r.center().x + (i as f32 - 0.5) * 30.0 * k, r.center().y),
                vec2(26.0 * k, 20.0 * k),
            );
            match fill {
                Some(f) => b.rrect(key, 3.0 * k, Fill::Solid(*f)),
                None => b.rrect(key, 3.0 * k, Fill::Solid(pal.well)),
            }
            let ink = match fill {
                Some(f) => ensure_contrast(on_ink, *f, 4.5),
                None => pal.ink2,
            };
            say(b, s, key, letter, Role::Label, ink, Align2::CENTER_CENTER);
        }
    });
}

/// The inspector's level row under `choice`: a value bar, or round 39's slim bar.
pub fn values(p: &Painter, r: Rect, s: &Style, choice: super::owner_look::ValueStyle) {
    with_brush(p, |b| {
        let pal = Pal::of(s);
        let k = s.k;
        b.rect(r, Fill::Solid(pal.panel));
        let row = Rect::from_center_size(r.center(), vec2(r.width() - 10.0 * k, 22.0 * k));
        let v = 0.62;
        match choice {
            super::owner_look::ValueStyle::Bars => {
                b.rrect(row, 3.0 * k, Fill::Solid(pal.well));
                let fill = Rect::from_min_size(row.min, vec2(row.width() * v, row.height()));
                b.rrect(fill, 3.0 * k, Fill::Solid(with_alpha(pal.accent, 0.35)));
                let inner = row.shrink2(vec2(6.0 * k, 0.0));
                say(
                    b,
                    s,
                    inner,
                    "Level",
                    Role::Label,
                    pal.ink1,
                    Align2::LEFT_CENTER,
                );
                say(
                    b,
                    s,
                    inner,
                    "\u{2212}6.0 dB",
                    Role::Label,
                    pal.ink1,
                    Align2::RIGHT_CENTER,
                );
            }
            super::owner_look::ValueStyle::Slim => {
                let label = Rect::from_min_size(row.min, vec2(44.0 * k, row.height()));
                say(
                    b,
                    s,
                    label,
                    "Level",
                    Role::Label,
                    pal.ink2,
                    Align2::LEFT_CENTER,
                );
                let value = Rect::from_min_max(pos2(row.right() - 48.0 * k, row.top()), row.max);
                say(
                    b,
                    s,
                    value,
                    "\u{2212}6.0 dB",
                    Role::Label,
                    pal.ink1,
                    Align2::RIGHT_CENTER,
                );
                let (x0, x1) = (label.right() + 4.0 * k, value.left() - 6.0 * k);
                let y = row.center().y;
                b.hline(x0, x1, y, 3.0 * k, pal.bar_track);
                let xv = x0 + (x1 - x0) * v;
                b.hline(x0, xv, y, 3.0 * k, pal.accent);
                b.circle(pos2(xv, y), 4.0 * k, Fill::Solid(pal.ink1));
            }
        }
    });
}

/// Three clips on their lane under `choice`, each a short MIDI phrase in its body.
pub fn clips(p: &Painter, r: Rect, s: &Style, choice: super::owner_look::ClipColour) {
    super::owner_look::with_clip_colour(choice, || {
        with_brush(p, |b| {
            let k = s.k;
            let t = &s.t;
            let lane = t.panel;
            b.rect(r, Fill::Solid(lane));
            let w = (r.width() - 8.0 * k) / 3.0;
            for (i, (_, c)) in STRIPS.iter().take(3).enumerate() {
                let clip = Rect::from_min_size(
                    pos2(
                        r.left() + 2.0 * k + i as f32 * (w + 2.0 * k),
                        r.top() + 8.0 * k,
                    ),
                    vec2(w, r.height() - 16.0 * k),
                );
                let large = crate::kit::color::track_mark(rgb(*c), t);
                let body = super::clips_chrome::body(large, lane, t);
                b.rrect(clip, 3.0 * k, Fill::Solid(body));
                let note = super::clips_chrome::note_tone(large, body);
                for j in 0..4 {
                    let y = clip.bottom() - (6.0 + 7.0 * ((j * 3 + i) % 5) as f32) * k;
                    let x = clip.left() + (4.0 + j as f32 * (w - 8.0 * k) / 4.0 / k) * k;
                    b.hline(x, x + (w - 16.0 * k) / 5.0, y, 3.0 * k, note);
                }
            }
        })
    });
}

/// The top bar's position in its glass under `choice`: "12.3" and its ticks.
pub fn clock(p: &Painter, r: Rect, s: &Style, choice: super::owner_look::ClockFace) {
    use super::owner_look::ClockFace;
    with_brush(p, |b| {
        let k = s.k;
        b.rect(r, Fill::Solid(s.t.panel));
        let glass_r = Rect::from_center_size(r.center(), vec2(r.width() - 16.0 * k, 34.0 * k));
        let glass = crate::kit::lcd::glass(b, glass_r, s);
        let fit = |c: Color32, need: f32| ensure_contrast(c, glass, need);
        let base = glass_r.center().y + 11.0 * k;
        let x = glass_r.right() - 40.0 * k;
        match choice {
            ClockFace::Segments => {
                let ink = fit(mix(s.t.highlight, s.t.text, 0.45), 4.5);
                let ghost = mix(glass, s.t.text, if s.t.dark { 0.07 } else { 0.09 });
                let w = crate::kit::lcd::width("12.3", 22.0 * k);
                crate::kit::lcd::paint(b, x - w, base, 22.0 * k, "12.3", ink, ghost, s);
                crate::kit::lcd::paint(
                    b,
                    x + 2.0 * k,
                    base,
                    12.0 * k,
                    ".096",
                    mix(ink, glass, 0.3),
                    ghost,
                    s,
                );
            }
            face => {
                let ink = match face {
                    ClockFace::Gold => fit(s.t.readout_or(s.t.text, false), 4.5),
                    _ => fit(s.t.text, 7.0),
                };
                let big = Rect::from_min_max(
                    pos2(glass_r.left(), glass_r.top()),
                    pos2(x, base + 2.0 * k),
                );
                say(b, s, big, "12.3", Role::Display, ink, Align2::RIGHT_BOTTOM);
                let small = Rect::from_min_max(
                    pos2(x + 2.0 * k, glass_r.top()),
                    pos2(glass_r.right(), base),
                );
                say(
                    b,
                    s,
                    small,
                    ".096",
                    Role::Label,
                    fit(s.t.text_dim, 4.5),
                    Align2::LEFT_BOTTOM,
                );
            }
        }
    });
}

/// A display's curve with its level under `choice`: the figure off the curve in the
/// scale's gutter (*Clear of the curves*), or on the curve it names.
pub fn tags(p: &Painter, r: Rect, s: &Style, choice: super::owner_look::TagPlace) {
    use super::owner_look::TagPlace;
    with_brush(p, |b| {
        let k = s.k;
        let ink = crate::views::fx::canvas::Ink::of(s);
        b.rrect(r, 3.0 * k, Fill::Solid(ink.ground));
        let gutter = 40.0 * k;
        let plot = Rect::from_min_max(r.min, pos2(r.right() - gutter, r.bottom()));
        let pts: Vec<Pos2> = (0..=24)
            .map(|i| {
                let t = i as f32 / 24.0;
                pos2(
                    plot.left() + t * plot.width(),
                    plot.center().y + (t * 7.0).sin() * 9.0 * k - t * 8.0 * k,
                )
            })
            .collect();
        b.polyline(&pts, 1.6 * k, ink.hue);
        let level = plot.center().y - 10.0 * k;
        b.hline(
            plot.left(),
            plot.right(),
            level,
            k,
            with_alpha(ink.danger, 0.8),
        );
        let at = match choice {
            TagPlace::OnCurves => Rect::from_center_size(
                pos2(plot.center().x, level - 7.0 * k),
                vec2(60.0 * k, 12.0 * k),
            ),
            _ => Rect::from_min_max(
                pos2(plot.right() + 3.0 * k, level - 6.0 * k),
                pos2(r.right(), level + 6.0 * k),
            ),
        };
        say(
            b,
            s,
            at,
            "\u{2212}3.2 dB",
            Role::Micro,
            ensure_contrast(ink.danger, ink.ground, 4.5),
            Align2::CENTER_CENTER,
        );
    });
}

/// The mixer with its returns docked under `choice`: at the window's edge, the room before
/// them filled with the next empty strips, or just after the last strip.
pub fn dock(p: &Painter, r: Rect, s: &Style, choice: super::owner_look::DockPlace) {
    with_brush(p, |b| {
        let pal = Pal::of(s);
        let k = s.k;
        b.rect(r, Fill::Solid(pal.base));
        let w = 14.0 * k;
        let strip = |b: &mut Brush, x: f32, fill: Color32| {
            b.rect(
                Rect::from_min_size(
                    pos2(x, r.top() + 4.0 * k),
                    vec2(w - 2.0 * k, r.height() - 8.0 * k),
                ),
                Fill::Solid(fill),
            );
        };
        for i in 0..5 {
            strip(b, r.left() + 4.0 * k + i as f32 * w, pal.surface);
        }
        let ret_x = match choice {
            super::owner_look::DockPlace::Edge => {
                for i in 5..8 {
                    strip(b, r.left() + 4.0 * k + i as f32 * w, pal.empty);
                }
                r.right() - 4.0 * k - 2.0 * w
            }
            super::owner_look::DockPlace::AfterStrips => r.left() + 8.0 * k + 5.0 * w,
        };
        b.vline(
            ret_x - 2.0 * k,
            r.top() + 4.0 * k,
            r.bottom() - 4.0 * k,
            k,
            pal.ink3,
        );
        for i in 0..2 {
            strip(b, ret_x + i as f32 * w, mix(pal.surface, pal.accent, 0.25));
        }
    });
}

/// A maximised area under `choice`: with the inspector beside it, or the whole workspace.
pub fn maximise(p: &Painter, r: Rect, s: &Style, choice: super::owner_look::MaximiseKeeps) {
    with_brush(p, |b| {
        let pal = Pal::of(s);
        let k = s.k;
        b.rect(r, Fill::Solid(pal.base));
        let inner = r.shrink(4.0 * k);
        let area = match choice {
            super::owner_look::MaximiseKeeps::Inspector => {
                let insp =
                    Rect::from_min_max(pos2(inner.right() - 40.0 * k, inner.top()), inner.max);
                b.rect(insp, Fill::Solid(pal.panel));
                for j in 0..4 {
                    let y = insp.top() + (8.0 + 9.0 * j as f32) * k;
                    b.hline(
                        insp.left() + 4.0 * k,
                        insp.right() - 4.0 * k,
                        y,
                        2.0 * k,
                        pal.well,
                    );
                }
                Rect::from_min_max(inner.min, pos2(insp.left() - 3.0 * k, inner.bottom()))
            }
            super::owner_look::MaximiseKeeps::Nothing => inner,
        };
        b.rect(area, Fill::Solid(pal.surface));
        for j in 0..3 {
            let y = area.top() + (10.0 + 13.0 * j as f32) * k;
            let x = area.left() + (6.0 + 18.0 * j as f32) * k;
            b.rrect(
                Rect::from_min_size(pos2(x, y), vec2(40.0 * k, 9.0 * k)),
                2.0 * k,
                Fill::Solid(mix(pal.surface, pal.accent, 0.35)),
            );
        }
    });
}

/// The top bar's inputs under `choice` (0 plain, 1 + automation, 2 + typing keyboard, 3
/// both): the loop key, then the extras, then the metronome.
pub fn topbar(p: &Painter, r: Rect, s: &Style, choice: usize) {
    use crate::kit::glyph::{self, Glyph};
    with_brush(p, |b| {
        let pal = Pal::of(s);
        let k = s.k;
        b.rect(r, Fill::Solid(s.t.panel));
        let mut keys = vec![Glyph::Play, Glyph::Loop];
        if choice & 1 == 1 {
            keys.push(Glyph::Automate);
        }
        if choice & 2 == 2 {
            keys.push(Glyph::Keyboard);
        }
        keys.push(Glyph::Metronome);
        let side = 20.0 * k;
        let x0 = r.center().x - keys.len() as f32 * (side + 4.0 * k) * 0.5;
        for (i, g) in keys.iter().enumerate() {
            let key = Rect::from_min_size(
                pos2(x0 + i as f32 * (side + 4.0 * k), r.center().y - side * 0.5),
                vec2(side, side),
            );
            b.rrect(key, 3.0 * k, Fill::Solid(pal.well));
            glyph::paint(b, key.shrink(4.0 * k), *g, pal.ink1);
        }
    });
}

/// The tags row by index: 0 clear of the curves, 1 on them, 2 beside the graph (a lane
/// above the trace for the figures, a margin at its right for the levels: ADR 0175's
/// third choice, `polish`'s).
pub fn tags_at(p: &Painter, r: Rect, s: &Style, i: usize) {
    use super::owner_look::TagPlace;
    match i {
        0 => tags(p, r, s, TagPlace::Clear),
        1 => tags(p, r, s, TagPlace::OnCurves),
        _ => with_brush(p, |b| {
            let k = s.k;
            let ink = crate::views::fx::canvas::Ink::of(s);
            b.rrect(r, 3.0 * k, Fill::Solid(ink.ground));
            let lane = Rect::from_min_max(r.min, pos2(r.right() - 40.0 * k, r.top() + 14.0 * k));
            b.rect(lane, Fill::Solid(mix(ink.ground, ink.dim, 0.08)));
            let fig = ensure_contrast(ink.danger, ink.ground, 4.5);
            for j in 0..3 {
                let at = Rect::from_center_size(
                    pos2(
                        lane.left() + lane.width() * (0.2 + 0.3 * j as f32),
                        lane.center().y,
                    ),
                    vec2(36.0 * k, 12.0 * k),
                );
                say(
                    b,
                    s,
                    at,
                    ["\u{2212}2.1", "\u{2212}3.2", "\u{2212}1.4"][j],
                    Role::Micro,
                    fig,
                    Align2::CENTER_CENTER,
                );
            }
            let plot = Rect::from_min_max(
                pos2(r.left(), lane.bottom()),
                pos2(r.right() - 40.0 * k, r.bottom()),
            );
            let pts: Vec<Pos2> = (0..=24)
                .map(|n| {
                    let t = n as f32 / 24.0;
                    pos2(
                        plot.left() + t * plot.width(),
                        plot.center().y + (t * 7.0).sin() * 7.0 * k,
                    )
                })
                .collect();
            b.polyline(&pts, 1.6 * k, ink.hue);
            let level = plot.center().y - 6.0 * k;
            b.hline(
                plot.left(),
                plot.right(),
                level,
                k,
                with_alpha(ink.danger, 0.8),
            );
            let margin = Rect::from_min_max(
                pos2(plot.right() + 3.0 * k, level - 6.0 * k),
                pos2(r.right(), level + 6.0 * k),
            );
            say(
                b,
                s,
                margin,
                "\u{2212}1.0",
                Role::Micro,
                fig,
                Align2::LEFT_CENTER,
            );
        }),
    }
}

// ---- the rows above *Layout and controls* (`workspace_settings`) ---------------------------

/// A unit's knobs and deck in its own face (`on`) or in the house look: Comprimo's.
pub fn faces(p: &Painter, r: Rect, s: &Style, on: bool) {
    use crate::kit::knob::{KnobLook, KnobSize};
    let us = if on {
        s.skinned(crate::kit::skin::of_effect(
            cantus_core::EffectKind::Compressor,
        ))
    } else {
        *s
    };
    with_brush(p, |b| {
        let k = s.k;
        b.rrect(r, 4.0 * k, Fill::Solid(us.t.deck));
        for (i, v) in [0.35f32, 0.7, 0.5].iter().enumerate() {
            let c = pos2(r.left() + r.width() * (0.2 + 0.3 * i as f32), r.center().y);
            crate::kit::knob::paint(b, c, &us, State::REST, &KnobLook::new(KnobSize::S, *v, 0.0));
        }
    });
}

/// Two strips' jacks and the route between them in the cable look `style`.
pub fn cables(p: &Painter, r: Rect, s: &Style, style: crate::settings::CableStyle) {
    use super::mixer::wires;
    use crate::settings::CableStyle;
    with_brush(p, |b| {
        let pal = Pal::of(s);
        let k = s.k;
        b.rect(r, Fill::Solid(pal.base));
        let a = pos2(r.left() + 24.0 * k, r.top() + 14.0 * k);
        let z = pos2(r.right() - 24.0 * k, r.top() + 14.0 * k);
        for j in [a, z] {
            b.circle(j, 4.5 * k, Fill::Solid(pal.well));
            b.circle(j, 2.0 * k, Fill::Solid(pal.ink3));
        }
        let mut pts = Vec::new();
        match style {
            CableStyle::Subway => wires::subway(&mut pts, a, z, a.y + 22.0 * k),
            CableStyle::Jack => {
                let sag = wires::jack_sag(z.x - a.x).min(30.0 * k);
                let ca = wires::catenary_a(z.x - a.x, sag);
                wires::jack_cord(&mut pts, a, z, sag, ca);
            }
            _ => wires::patch(&mut pts, a, z, wires::sag(z.x - a.x).min(30.0 * k)),
        }
        let w = 2.4 * k;
        b.polyline(&pts, w, pal.accent);
        if style.gleams() {
            b.polyline(&pts, w * 0.4, mix(pal.accent, pal.ink1, 0.6));
        }
    });
}

/// A fader's groove and its cap in the design `cap`.
pub fn fader(p: &Painter, r: Rect, s: &Style, cap: crate::kit::fader::FaderCap) {
    with_brush(p, |b| {
        let pal = Pal::of(s);
        let k = s.k;
        b.rect(r, Fill::Solid(pal.surface));
        let groove = Rect::from_center_size(r.center(), vec2(4.0 * k, r.height() - 8.0 * k));
        b.rrect(groove, 2.0 * k, Fill::Solid(pal.groove));
        use crate::kit::fader::FaderCap;
        if cap.desk_only() || cap == FaderCap::Metal {
            // r48:desk — the desk's own designs as the desk draws them (their tiles were
            // empty: `paint_chosen_cap` leaves them to the mixer).
            let size = if cap == FaderCap::StudioLine {
                vec2(24.0, 14.0)
            } else {
                vec2(20.0, 34.0)
            };
            let cr = b.snap_rect(Rect::from_center_size(r.center(), size * k));
            let hue = crate::views::mixer::head::bright_band(s, rgb(STRIPS[2].1)).0;
            let _ = crate::views::mixer::cap::paint(b, cr, &pal, pal.ink1, false, cap, Some(hue));
            return;
        }
        let rail = Rect::from_center_size(r.center(), vec2(40.0 * k, r.height() - 8.0 * k));
        let cr = crate::kit::fader::cap_rect(rail, s, 0.6);
        let _ = crate::kit::fader::paint_chosen_cap(b, cr, s, State::REST, cap);
    });
}

/// The mixer's pan knob in the design `knob`, turned a little.
pub fn desk_knob(p: &Painter, r: Rect, s: &Style, knob: crate::kit::knob_slate::DeskKnob) {
    use crate::kit::knob::{KnobLook, KnobSize};
    with_brush(p, |b| {
        let pal = Pal::of(s);
        b.rect(r, Fill::Solid(pal.surface));
        for (i, v) in [0.5f32, 0.7].iter().enumerate() {
            let c = pos2(r.center().x + (i as f32 - 0.5) * 44.0 * s.k, r.center().y);
            crate::kit::knob_slate::desk_next(knob, Some(rgb(STRIPS[i].1)));
            crate::kit::knob::paint(b, c, s, State::REST, &KnobLook::new(KnobSize::M, *v, 0.5));
        }
    });
}

// ---- round 45's second answers -------------------------------------------------------------

/// Three knobs of a unit in its own face (`kind`'s skin): by section, `up` in size, each in
/// `hues[i]`; or as the unit draws them, `size` in its own hue. One at its default, so the
/// arc only away from it shows.
fn unit_knobs(
    p: &Painter,
    r: Rect,
    s: &Style,
    kind: cantus_core::EffectKind,
    size: crate::kit::knob::KnobSize,
    hues: Option<[Color32; 3]>,
) {
    use crate::kit::knob::KnobLook;
    let us = s.skinned(crate::kit::skin::of_effect(kind));
    with_brush(p, |b| {
        b.rrect(r, 4.0 * s.k, Fill::Solid(us.t.deck));
        let knobs = [(0.30f32, 0.62f32), (0.55, 0.30), (0.40, 0.40)];
        for (i, (v, d)) in knobs.iter().enumerate() {
            let c = pos2(r.left() + r.width() * (0.2 + 0.3 * i as f32), r.center().y);
            let ks = match hues {
                Some(h) => us.with_hue(h[i]),
                None => us,
            };
            crate::kit::knob::paint(b, c, &ks, State::REST, &KnobLook::new(size, *v, *d));
        }
    });
}

/// Comprimo's small knobs under `choice`: by section (a size up; Dynamics its amber, Time
/// sea-green, Output blue), or its original row in its amber.
pub fn comprimo(p: &Painter, r: Rect, s: &Style, choice: more::CulmenKnobs) {
    use crate::kit::knob::KnobSize;
    let kind = cantus_core::EffectKind::Compressor;
    let us = s.skinned(crate::kit::skin::of_effect(kind));
    match choice {
        more::CulmenKnobs::Sections => {
            let h = [
                us.hue,
                crate::views::fx::maximizer::section_hue(1, &us),
                crate::views::fx::maximizer::section_hue(2, &us),
            ];
            unit_knobs(p, r, s, kind, KnobSize::Ml, Some(h));
        }
        more::CulmenKnobs::Original => unit_knobs(p, r, s, kind, KnobSize::M, None),
    }
}

/// Multiplex's band knobs under `choice`: by section (a size up; above coral, below
/// sea-green, response blue), or its original row in its own colour.
pub fn multiplex(p: &Painter, r: Rect, s: &Style, choice: more::CulmenKnobs) {
    use crate::kit::knob::KnobSize;
    let kind = cantus_core::EffectKind::Multiband;
    match choice {
        more::CulmenKnobs::Sections => {
            let us = s.skinned(crate::kit::skin::of_effect(kind));
            let h = std::array::from_fn(|g| crate::views::fx::multiband::section_hue_of(g, &us));
            unit_knobs(p, r, s, kind, KnobSize::M, Some(h));
        }
        more::CulmenKnobs::Original => unit_knobs(p, r, s, kind, KnobSize::S, None),
    }
}

/// An octave of keys from middle C with their names under `choice`: C4 D4 E4… or Do4 Re4
/// Mi4… (the octave as Cantus numbers it).
pub fn note_names(p: &Painter, r: Rect, s: &Style, choice: crate::note_names::NoteNames) {
    crate::note_names::with(choice, || {
        with_brush(p, |b| {
            let k = s.k;
            let pal = Pal::of(s);
            b.rect(r, Fill::Solid(pal.base));
            let white = [0, 2, 4, 5, 7, 9, 11];
            let w = r.width() / 7.0;
            let keys = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - 16.0 * k));
            let (ivory, ebony) = if s.t.dark {
                (
                    mix(pal.ink1, pal.surface, 0.1),
                    mix(pal.base, Color32::BLACK, 0.4),
                )
            } else {
                (Color32::WHITE, pal.ink1)
            };
            for (i, pc) in white.iter().enumerate() {
                let key = Rect::from_min_max(
                    pos2(keys.left() + i as f32 * w + 0.5, keys.top()),
                    pos2(keys.left() + (i + 1) as f32 * w - 0.5, keys.bottom()),
                );
                b.rect(key, Fill::Solid(ivory));
                let label = Rect::from_min_max(
                    pos2(key.left(), keys.bottom()),
                    pos2(key.right(), r.bottom()),
                );
                say(
                    b,
                    s,
                    label,
                    &crate::note_names::name(60 + *pc as u8),
                    Role::Micro,
                    pal.ink1,
                    Align2::CENTER_CENTER,
                );
            }
            for i in [0usize, 1, 3, 4, 5] {
                let x = keys.left() + (i + 1) as f32 * w;
                let blk = Rect::from_min_max(
                    pos2(x - w * 0.3, keys.top()),
                    pos2(x + w * 0.3, keys.top() + keys.height() * 0.6),
                );
                b.rect(blk, Fill::Solid(ebony));
            }
        })
    });
}
