//! Settings › Appearance › **Logo and icon** (round 51, the owner's request R3, board
//! `peticion-logo-*.png`): the ten logos and the user's own in one row, *Upload image…* and
//! *Remove*, the logo's colours, the taskbar icon's colour, and a preview of what the
//! taskbar shows at 16, 24, 32 and 48 px and of the next splash.
//!
//! Before it the logo sat at the end of *Themes* and the icon's colour in *Look*; the owner
//! thought both were lost. The user's own picture is checked on a worker
//! (`kit::logo_own::Job`), copied into the settings folder (never into a song) and worn by
//! the window's and the taskbar's icon and by the splash; *Remove* goes back to Cantus's.
//! With it worn, its colours stay as drawn: *Logo colours* reads Original and the icon's
//! colour does not apply. The Cantus name stays in About and in the window's title
//! (TRADEMARKS.md).

use super::appearance::change;
use super::workspace_widgets as w;
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::appearance::{IconColour, IconPreset};
use crate::kit::chips::chips;
use crate::kit::dialog::{self, Kind};
use crate::kit::logo::{self, Logo, LogoChoice, Tint};
use crate::kit::logo_own::{self, Now, OwnLogo};
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{color, with_brush, Fill, Style};
use egui::{Align2, Context, Id, Pos2, Rect, Sense, TextureHandle, Ui, Vec2};
use resvg::tiny_skia::Pixmap;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The label column of the tab's rows, in points at 100 %.
const LABEL_W: f32 = 140.0;
/// A logo's tile: its side at most, in points at 100 % (the board: 64 + 8).
const TILE: f32 = 72.0;
/// Between two tiles.
const GAP: f32 = 12.0;
/// The taskbar's sizes the preview shows.
pub const SIZES: [u32; 4] = [16, 24, 32, 48];

/// The tab.
pub fn tab(app: &mut CantusApp, ui: &mut Ui) {
    let s = Style::current();
    let k = s.k;
    take_drop(app, ui);
    caption(ui, &t("logo_own.where"), s.t.text_dim);
    ui.add_space(4.0 * k);
    tiles(app, ui);
    ui.add_space(8.0 * k);
    caption(ui, &t("logo_own.hint"), s.t.text_dim);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0 * k;
        let busy = app.appearance_page.logo_job.is_some();
        let up = if busy {
            t("logo_own.checking")
        } else {
            t("logo_own.upload")
        };
        if dialog::button_ui(ui, &up, Kind::Primary, !busy) {
            pick(app);
        }
        let has = app.appearance.own_logo.is_some();
        if has && dialog::button_ui(ui, &t("logo_own.remove"), Kind::Quiet, true) {
            change(app, |a| a.own_logo = None);
            app.appearance_page.logo_message = Some((t("logo_own.removed"), false));
        }
    });
    if let Some((m, bad)) = app.appearance_page.logo_message.clone() {
        caption(ui, &m, if bad { s.t.danger } else { s.t.text_dim });
    }
    if let Some(own) = app.appearance.own_logo.clone().filter(|o| o.on) {
        if let Now::Failed(p) = logo_own::current(&app.settings_dir(), &own.file) {
            caption(
                ui,
                &tf("logo_own.missing", &[("why", &p.message())]),
                s.t.danger,
            );
        }
    }
    ui.add_space(10.0 * k);
    let own_on = app.appearance.own_logo.as_ref().is_some_and(|o| o.on);
    // The logo's colours: Original while the user's own is worn.
    ui.horizontal(|ui| {
        w::row_label_left(ui, "theme.logo.tint", LABEL_W, 26.0);
        const TINTS: [Tint; 3] = [Tint::Original, Tint::Theme, Tint::Icon];
        let mut sel = if own_on {
            0
        } else {
            TINTS
                .iter()
                .position(|x| *x == app.appearance.logo.tint)
                .unwrap_or(0)
        };
        let labels = [
            Src::Key("logo_own.tint.original"),
            Src::Key("logo_own.tint.theme"),
            Src::Key("logo_own.tint.icon"),
        ];
        if chips(ui, &mut sel, &labels, !own_on, &t("theme.logo.tint")).changed() {
            let tint = TINTS[sel];
            change(app, |a| a.logo.tint = tint);
        }
    });
    // The taskbar icon's colour: the board's five, the shipped colours behind *Other…*.
    ui.horizontal(|ui| {
        w::row_label_left(ui, "look.icon.colour", LABEL_W, 26.0);
        let current = app.appearance.icon;
        let other = match current {
            IconColour::Preset(p) if p != IconPreset::Graphite => Some(t(p.name_key())),
            IconColour::Custom(_) => Some(t("look.icon.custom")),
            _ => None,
        };
        let other_word = match &other {
            Some(n) => format!("{n}…"),
            None => t("logo_own.icon.other"),
        };
        let mut sel = match current {
            IconColour::Auto => 0,
            IconColour::Original => 1,
            IconColour::Theme => 2,
            IconColour::Preset(IconPreset::Graphite) => 3,
            _ => 4,
        };
        let labels = [
            Src::Key("logo_own.icon.auto"),
            Src::Key("logo_own.icon.original"),
            Src::Key("logo_own.icon.theme"),
            Src::Key("logo_own.icon.graphite"),
            Src::Str(&other_word),
        ];
        let resp = chips(ui, &mut sel, &labels, !own_on, &t("look.icon.colour"));
        if resp.changed() || (resp.clicked() && sel == 4) {
            let c = match sel {
                0 => IconColour::Auto,
                1 => IconColour::Original,
                2 => IconColour::Theme,
                3 => IconColour::Preset(IconPreset::Graphite),
                _ => {
                    app.appearance_page.icon_picker = Some(resp.rect.right_bottom());
                    current
                }
            };
            change(app, |a| a.icon = c);
        }
    });
    let note = if own_on {
        "logo_own.note_own"
    } else {
        "logo_own.note"
    };
    caption(ui, &t(note), s.t.placeholder);
    ui.add_space(12.0 * k);
    crate::kit::dialog_parts::head(ui, &t("logo_own.preview"));
    preview(app, ui);
}

/// The ten logos and the user's own, in one row.
fn tiles(app: &mut CantusApp, ui: &mut Ui) {
    let s = Style::current();
    let k = s.k;
    let avail = ui.available_width();
    let side = ((avail - 10.0 * GAP * k) / 11.0).clamp(40.0 * k, TILE * k);
    let choice = app.appearance.logo;
    let own = app.appearance.own_logo.clone();
    let own_on = own.as_ref().is_some_and(|o| o.on);
    let tokens = crate::kit::tokens::current();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(GAP * k, GAP * k);
        for logo in Logo::all() {
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
            let on = !own_on && choice.number == logo.0;
            tile_ground(ui, rect, on, resp.hovered(), true);
            let this = LogoChoice {
                number: logo.0,
                tint: choice.tint,
            };
            // r51:panels — from the kit's atlas: the eleven tiles are one draw call, not one
            // texture each.
            let inner = rect.shrink(side * 0.11);
            let px = (inner.width() * ui.ctx().pixels_per_point()).round() as u32;
            let gen = if this.tint == Tint::Original {
                0
            } else {
                tokens.generation
            };
            let key = crate::kit::cache::key(("logo51", this.number, this.tint as u8, gen, px));
            with_brush(ui.painter(), |b| {
                atlas_picture(b, inner, key, px, || {
                    let svg = logo::svg_for(this.logo(), this.tint, &tokens, px);
                    logo::render_svg(&svg, px).map(|img| bytes_of(&img))
                });
            });
            let resp = resp.on_hover_text(t(logo.name_key()));
            if resp.clicked() {
                change(app, |a| {
                    a.logo.number = logo.0;
                    if let Some(o) = &mut a.own_logo {
                        o.on = false;
                    }
                });
            }
        }
        // The user's own: «+ Your logo» until there is one, then its picture.
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
        let img =
            own.as_ref()
                .and_then(|o| match logo_own::current(&app.settings_dir(), &o.file) {
                    Now::Ready(i) => Some(i),
                    _ => None,
                });
        tile_ground(ui, rect, own_on, resp.hovered(), img.is_some());
        let ppp = ui.ctx().pixels_per_point();
        match &img {
            Some(i) => {
                let inner = rect.shrink(side * 0.11);
                let px = (inner.width() * ppp).round() as u32;
                let key = crate::kit::cache::key(("own-logo51", i.id, px));
                with_brush(ui.painter(), |b| {
                    atlas_picture(b, inner, key, px, || {
                        i.render(px).map(|p| p.data().to_vec())
                    });
                });
            }
            None => {
                with_brush(ui.painter(), |b| {
                    let ink = if resp.hovered() {
                        s.t.text
                    } else {
                        s.t.text_dim
                    };
                    let plus = Rect::from_min_size(rect.min, Vec2::new(side, side * 0.55));
                    let _ = text::paint(
                        b,
                        plus.translate(Vec2::new(0.0, side * 0.08)),
                        &Text::new("+", Role::Hero, ink).align(Align2::CENTER_CENTER),
                        s.tk(),
                    );
                    let word = Rect::from_min_max(
                        Pos2::new(rect.left() + 2.0, rect.top() + side * 0.58),
                        Pos2::new(rect.right() - 2.0, rect.bottom() - side * 0.1),
                    );
                    let _ = text::paint(
                        b,
                        word,
                        &Text::key("logo_own.yours", Role::Label, ink)
                            .align(Align2::CENTER_CENTER)
                            .policy(Policy::Elide(Elide::End)),
                        s.tk(),
                    );
                });
            }
        }
        let resp = resp.on_hover_text(t("logo_own.yours_tip"));
        if resp.clicked() {
            match own {
                Some(_) if img.is_some() && !own_on => change(app, |a| {
                    if let Some(o) = &mut a.own_logo {
                        o.on = true;
                    }
                    a.logo.tint = Tint::Original;
                }),
                Some(_) if img.is_some() => {}
                _ => pick(app),
            }
        }
    });
}

/// A logo's tile: the raised tile (or, for an empty own tile, only its outline), the
/// chosen one framed in the selection.
fn tile_ground(ui: &Ui, rect: Rect, on: bool, hovered: bool, filled: bool) {
    let s = Style::current();
    let k = s.k;
    with_brush(ui.painter(), |b| {
        let r = b.snap_rect(rect);
        if filled {
            let fill = if hovered && !on {
                color::mix(s.t.panel_raised, s.t.text, 0.06)
            } else {
                s.t.panel_raised
            };
            b.rrect(r, s.r(6.0), Fill::Solid(fill));
        } else {
            b.rrect_stroke(
                r.shrink(0.6 * k),
                s.r(6.0),
                1.2 * k,
                if hovered { s.t.text_dim } else { s.t.edge },
            );
        }
        if on {
            b.rrect_stroke(r.shrink(0.75 * k), s.r(6.0), 1.5 * k, s.t.selection);
        }
    });
}

/// *Upload image…*: the system's dialog (or the file a test named), then the check on a
/// worker.
fn pick(app: &mut CantusApp) {
    let path = app.appearance_page.next_pick.take().or_else(|| {
        rfd::FileDialog::new()
            .set_title(t("logo_own.dialog"))
            .add_filter(t("logo_own.filter"), &["png", "svg"])
            .pick_file()
    });
    if let Some(p) = path {
        start(app, p);
    }
}

/// Check `path` on a worker; the page polls it ([`poll`]).
pub fn start(app: &mut CantusApp, path: std::path::PathBuf) {
    app.appearance_page.logo_message = None;
    app.appearance_page.logo_job = Some(logo_own::Job::start(path, app.settings_dir()));
}

/// A picture dropped on the tab is an upload.
fn take_drop(app: &mut CantusApp, ui: &Ui) {
    let over = ui
        .ctx()
        .pointer_hover_pos()
        .is_some_and(|p| ui.clip_rect().contains(p));
    if !over {
        return;
    }
    let dropped = ui
        .ctx()
        .input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
    if let Some(p) = dropped {
        start(app, p);
    }
}

/// The outcome of an upload, once the worker has one: the picture is worn (its tint
/// Original), or the refusal is said.
pub fn poll(app: &mut CantusApp, ctx: &Context) {
    let Some(job) = &app.appearance_page.logo_job else {
        return;
    };
    let Some(out) = job.poll() else {
        ctx.request_repaint_after(std::time::Duration::from_millis(30));
        return;
    };
    app.appearance_page.logo_job = None;
    match out {
        Ok((file, img)) => {
            logo_own::remember(&app.settings_dir(), &file, img);
            change(app, |a| {
                a.own_logo = Some(OwnLogo { file, on: true });
                a.logo.tint = Tint::Original;
            });
            app.appearance_page.logo_message = Some((t("logo_own.in_use"), false));
            // One step of its own: the next gesture is another.
            app.sync_own_logo();
        }
        Err(p) => app.appearance_page.logo_message = Some((p.message(), true)),
    }
}

/// What the taskbar and the splash will show.
fn preview(app: &mut CantusApp, ui: &mut Ui) {
    let s = Style::current();
    let k = s.k;
    let avail = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail, 230.0 * k), Sense::hover());
    let splash_w = (avail * 0.42).min(360.0 * k);
    let bar_w = (avail - splash_w - 24.0 * k).max(160.0 * k);
    let bar = Rect::from_min_size(rect.min, Vec2::new(bar_w, 64.0 * k));
    let splash_h = splash_w * crate::boot::SIZE.y / crate::boot::SIZE.x;
    let splash = Rect::from_min_size(
        Pos2::new(rect.right() - splash_w, rect.top()),
        Vec2::new(splash_w, splash_h),
    );
    let ppp = ui.ctx().pixels_per_point();
    let light = app.taskbar.light();
    let backs = crate::kit::appearance::taskbar_previews();
    let back = backs[light as usize];
    let ink = backs[!light as usize];
    let own = app.own_logo_image();
    let tokens = crate::kit::tokens::current();
    let mark = app.appearance.icon.mark_on(&tokens, light);
    let mark_id = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        mark.hash(&mut h);
        h.finish()
    };
    with_brush(ui.painter(), |b| {
        let r = b.snap_rect(bar);
        b.rrect(r, s.r(6.0), Fill::Solid(back));
        let _ = text::paint(
            b,
            Rect::from_min_size(
                r.min + Vec2::new(10.0 * k, 4.0 * k),
                Vec2::new(200.0 * k, 14.0 * k),
            ),
            &Text::key("logo_own.taskbar", Role::Label, color::mix(ink, back, 0.25))
                .align(Align2::LEFT_CENTER),
            s.tk(),
        );
        let step = (r.width() - 24.0 * k) / 4.0;
        for (i, pt) in SIZES.iter().enumerate() {
            let x = r.left() + 16.0 * k + step * i as f32;
            let side = *pt as f32;
            let at =
                Rect::from_min_size(Pos2::new(x, r.bottom() - 8.0 * k - side), Vec2::splat(side));
            // From the kit's atlas: the four sizes in one draw call with the taskbar.
            let px = (side * ppp).round() as u32;
            match &own {
                Some(o) => {
                    let key = crate::kit::cache::key(("own-logo51", o.id, px));
                    atlas_picture(b, at, key, px, || o.render(px).map(|p| p.data().to_vec()));
                }
                None => {
                    let key = crate::kit::cache::key(("mark51", mark_id, px));
                    atlas_picture(b, at, key, px, || {
                        crate::window_icon::render(&mark, px).map(|p| p.data().to_vec())
                    });
                }
            }
            let _ = text::paint(
                b,
                Rect::from_min_size(
                    Pos2::new(at.right() + 6.0 * k, r.bottom() - 24.0 * k),
                    Vec2::new(50.0 * k, 16.0 * k),
                ),
                &Text::new(
                    &format!("{pt} px"),
                    Role::Label,
                    color::mix(ink, back, 0.25),
                )
                .align(Align2::LEFT_CENTER),
                s.tk(),
            );
        }
    });
    // The next splash, drawn by the splash's own painter.
    let px = (crate::boot::LOGO * splash_w / crate::boot::SIZE.x * ppp).round() as u32;
    let logo_tex = match &own {
        Some(o) => texture(ui.ctx(), ("own", o.id, px), || image(o.render(px))),
        None => {
            let c = app.appearance.logo;
            let gen = if c.tint == Tint::Original {
                0
            } else {
                tokens.generation
            };
            let id = ((c.number as u64) << 56) ^ ((c.tint as u64) << 48) ^ gen;
            texture(ui.ctx(), ("splash", id, px), || {
                let svg = logo::svg_for(c.logo(), c.tint, &tokens, px);
                logo::render_svg(&svg, px)
            })
        }
    };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(splash));
    with_brush(child.painter(), |b| {
        b.rrect(b.snap_rect(splash), s.r(8.0), Fill::Solid(s.t.ink));
    });
    child.set_clip_rect(splash);
    crate::boot::paint_preview(&mut child, logo_tex.as_ref());
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            Rect::from_min_size(
                Pos2::new(splash.left(), splash.bottom() + 4.0 * k),
                Vec2::new(splash.width(), 16.0 * k),
            ),
            &Text::key("logo_own.splash", Role::Label, s.t.text_dim).align(Align2::CENTER_CENTER),
            s.tk(),
        );
    });
}

/// A premultiplied pixmap as an image for a texture.
fn image(p: Option<Pixmap>) -> Option<egui::ColorImage> {
    let p = p?;
    Some(egui::ColorImage::from_rgba_premultiplied(
        [p.width() as usize, p.height() as usize],
        p.data(),
    ))
}

/// A picture `px` × `px` (premultiplied RGBA bytes from `make`) drawn at `rect` from the kit's
/// atlas, kept there under `key`: one quad with the brush's other shapes, no texture of its own.
fn atlas_picture(
    b: &mut crate::kit::Brush,
    rect: Rect,
    key: u64,
    px: u32,
    make: impl FnOnce() -> Option<Vec<u8>>,
) {
    let px = px.clamp(1, 512);
    let uv = b.layer(key, px as usize, px as usize, |pix| {
        if let Some(bytes) = make() {
            if bytes.len() == pix.data().len() {
                pix.data_mut().copy_from_slice(&bytes);
            }
        }
    });
    if let Some(uv) = uv {
        let ppp = b.ppp();
        let at = b.snap_rect(rect);
        b.layer_quad(
            Rect::from_min_size(at.min, Vec2::splat(px as f32 / ppp)),
            uv,
            1.0,
        );
    }
}

/// An image's premultiplied RGBA bytes.
fn bytes_of(img: &egui::ColorImage) -> Vec<u8> {
    img.pixels.iter().flat_map(|c| c.to_array()).collect()
}

type Textures = Arc<Mutex<HashMap<(&'static str, u64, u32), TextureHandle>>>;

/// A picture as a texture, made once per kind, id and pixel size.
fn texture(
    ctx: &Context,
    key: (&'static str, u64, u32),
    make: impl FnOnce() -> Option<egui::ColorImage>,
) -> Option<TextureHandle> {
    let store: Textures = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Textures>(Id::new("cantus-logo-own-textures"))
            .clone()
    });
    let mut map = store.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(t) = map.get(&key) {
        return Some(t.clone());
    }
    let img = make()?;
    let tex = ctx.load_texture(
        format!("cantus-logo-{}-{:x}-{}", key.0, key.1, key.2),
        img,
        egui::TextureOptions::LINEAR,
    );
    if map.len() > 48 {
        map.clear();
    }
    map.insert(key, tex.clone());
    Some(tex)
}

fn caption(ui: &mut Ui, words: &str, ink: egui::Color32) {
    let s = Style::current();
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0 * s.k), Sense::hover());
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            rect,
            &Text::new(words, Role::Label, ink)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End)),
            s.tk(),
        );
    });
}
