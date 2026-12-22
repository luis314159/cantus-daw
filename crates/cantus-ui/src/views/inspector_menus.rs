//! The inspector's lists, drawn with the kit's menu (FL's rows, a check column, bands).
//! A list is built when it opens — never every frame — and what is chosen runs at once.

use super::{Inspector, Subject, WIDTH};
use crate::app::CantusApp;
use crate::kit::menu::{Check, Item};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::Src;
use crate::kit::{widgets, Style};
use cantus_core::{
    Command, EffectId, EffectKind, FirmusParam, InstrumentKind, InstrumentSpec, NativeSpec,
    PadField, PadVoice, Send, StripId, TrackId, Waveform,
};
use egui::{pos2, Id, Key, Order, Ui};

/// Which list is open.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum MenuId {
    /// The panel's own ▸ menu.
    Panel,
    Instrument(TrackId),
    Route(TrackId),
    Output(StripId),
    AddInsert(StripId),
    Slot(StripId, EffectId),
    Send(StripId, StripId),
    Sidechain(StripId, EffectId),
    /// r41:key-wiring — the strip a track's instrument hears as its input (ADR 0154).
    TrackSidechain(TrackId),
    Wave(TrackId, FirmusParam),
    PadVoice(TrackId, usize),
    Choke(TrackId, usize),
    AddPad(TrackId),
    /// A linked clip's link row (round 26): select the copies, make unique, link to….
    ClipLink(TrackId, cantus_core::ClipId),
    /// Where a track's hosted instrument runs (round 29, ADR 0063).
    Hosting(TrackId),
    /// How a track's automation is written (round 31, ADR 0068).
    AutoMode(TrackId),
    /// Which editor a hosted plug-in shows, and its default (ADR 0073).
    HostedView(crate::views::plugin_notice::Target),
    /// How a track's hosted instrument hears per-note expression (round 33, ADR 0080).
    Expression(TrackId),
    /// r42:tuning-face — a track's tuning against the project's (ADR 0155).
    Tuning(TrackId),
    /// r42 fix-engine — how a track's hosted instrument is told its tuning (ADR 0156).
    TuningBy(TrackId),
}

/// What a row of a list does.
#[derive(Clone, Debug)]
enum Choice {
    Instrument(Box<InstrumentSpec>),
    Route(Option<StripId>),
    Output(crate::views::strip_outs::Target), // r47:inserts — a device output too
    AddEffect(EffectKind),
    Open,
    Up,
    Down,
    Bypass,
    Remove,
    /// Round 43, `polish` (`inserts_clip`).
    Duplicate,
    CopyInsert,
    CopyChain,
    PasteInserts,
    SendToggle,
    /// The send's tap: before the fader (and the pan law) or after (round 39: the row's
    /// switch moved here).
    SendPre,
    SendRemove,
    ShowStrip(StripId),
    Sidechain(Option<StripId>),
    Wave(Waveform),
    Voice(PadVoice),
    Choke(u8),
    AddPad(PadVoice),
    ResetWidth,
    Collapse,
    /// Round 20: open the device picker — swap this insert, or add from every effect.
    Swap,
    Browse,
    /// The link row's actions (round 26, ADR 0037).
    Link(super::track::LinkAct),
    /// Where a hosted plug-in runs, and reloading one that stopped (round 29, ADR 0063).
    Hosting(crate::views::plugin_notice::MenuAct),
    /// Which editor a hosted plug-in shows, and its default (ADR 0073).
    HostedView(crate::hosted_view::ViewAct),
    /// A hosted instrument's expression route (ADR 0080); `None` automatic.
    Expression(Option<cantus_core::external::ExprRoute>),
    /// MIDI learn of the insert's bypass (0) or mix (1), and forgetting them (round 29,
    /// review 4 of ADR 0062, #21).
    LearnSlot(u8),
    ForgetSlot,
    /// A track's automation mode (round 31, ADR 0068).
    AutoMode(cantus_core::AutoMode),
    /// r42:tuning-face — 0 follow the project, 1 equal temperament, 2 its own (the window).
    Tuning(u8),
    /// r42 fix-engine — MTS-ESP or per-note tuning for a hosted instrument (ADR 0156).
    TuningBy(cantus_core::external::TuningBy),
}

/// One row, owning its words until the list closes.
enum Label {
    Key(&'static str),
    Text(String),
}

struct Entry {
    label: Label,
    check: Check,
    enabled: bool,
    band: bool,
    choice: Option<Choice>,
    /// The key bound to the action the row runs, shown at its right as the arrangement's
    /// menus show theirs (round 26); `None` for a row that is no keymap action.
    key: Option<String>,
}

fn act(label: Label, check: Check, choice: Choice) -> Entry {
    Entry {
        label,
        check,
        enabled: true,
        band: false,
        choice: Some(choice),
        key: None,
    }
}

fn band(key: &'static str) -> Entry {
    Entry {
        label: Label::Key(key),
        check: Check::None,
        enabled: false,
        band: true,
        choice: None,
        key: None,
    }
}

fn radio(on: bool) -> Check {
    Check::Radio(on)
}

/// A hosted plug-in's rows: *Reload plug-in* under its own band while it is stopped, then
/// where it runs under *Runs* (round 29, review #32).
fn hosting_rows(
    rows: Vec<(String, Option<bool>, crate::views::plugin_notice::MenuAct)>,
    out: &mut Vec<Entry>,
) {
    let mut banded = false;
    for (label, on, a) in rows {
        if a == crate::views::plugin_notice::MenuAct::Reload {
            out.push(band("isolation.slot.stopped_band"));
        } else if !banded {
            banded = true;
            out.push(band("isolation.slot.band"));
        }
        let check = on.map_or(Check::None, radio);
        out.push(act(Label::Text(label), check, Choice::Hosting(a)));
    }
}

/// A hosted plug-in's *Editor* rows (ADR 0073): its own window | Cantus's view, and *Use as
/// default for this plug-in*, under their band.
fn view_rows(app: &CantusApp, target: crate::views::plugin_notice::Target, out: &mut Vec<Entry>) {
    let rows = crate::hosted_view::menu_rows(app, target);
    if rows.is_empty() {
        return;
    }
    out.push(band("hostedview.band"));
    for r in rows {
        let check = if r.radio {
            radio(r.on)
        } else if r.on {
            Check::On
        } else {
            Check::Off
        };
        out.push(act(
            Label::Key(r.label_key),
            check,
            Choice::HostedView(r.act),
        ));
    }
}

/// "3 · Reverb", or "Strip 3" for a strip with no name.
fn strip_entry(app: &CantusApp, id: StripId) -> String {
    let mut s = String::new();
    let n = app.project().strip_number(id).unwrap_or(0);
    let name = &app
        .project()
        .strip(id)
        .map(|x| x.name.clone())
        .unwrap_or_default();
    if name.is_empty() {
        super::strip_label(app, id, &mut s);
        if app.project().tracks_on_strip(id).next().is_some() {
            s = format!("{n} · {s}");
        }
    } else {
        s = format!("{n} · {name}");
    }
    s
}

fn build(id: MenuId, app: &CantusApp) -> Vec<Entry> {
    let p = app.project();
    let mut out = Vec::new();
    match id {
        MenuId::Panel => {
            out.push(act(
                Label::Key("inspector.reset_width"),
                Check::None,
                Choice::ResetWidth,
            ));
            out.push(act(
                Label::Key("inspector.collapse"),
                Check::None,
                Choice::Collapse,
            ));
        }
        MenuId::Instrument(t) => {
            let cur = p.track(t).map(|t| &t.instrument);
            let firmus = cur.is_some_and(|c| c.firmus().is_some());
            let kit = cur.is_some_and(|c| c.pulsus().is_some());
            let native = cur.and_then(|c| c.native().map(|n| n.kind));
            out.push(act(
                Label::Key("instrument.firmus"),
                radio(firmus),
                Choice::Instrument(Box::new(InstrumentSpec::Firmus(Default::default()))),
            ));
            out.push(act(
                Label::Key("instrument.pulsus"),
                radio(kit),
                Choice::Instrument(Box::new(InstrumentSpec::Pulsus(Default::default()))),
            ));
            // The native instruments (ADR 0023): the finished ones, and in a debug build
            // the scaffolds too, so an instrument can be tried while it is being built.
            let kinds: Vec<InstrumentKind> = if cfg!(debug_assertions) {
                InstrumentKind::ALL.to_vec()
            } else {
                InstrumentKind::ready_kinds().collect()
            };
            for kind in kinds {
                out.push(act(
                    Label::Key(kind.name_key()),
                    radio(native == Some(kind)),
                    // r33:mpe — a new instance comes with its MPE routes (ADR 0080)
                    Choice::Instrument(Box::new(InstrumentSpec::Native(
                        cantus_core::model::note_expr::defaults::with_routes(NativeSpec::new(kind)),
                    ))),
                ));
            }
        }
        MenuId::Route(t) => {
            let cur = p.track(t).and_then(|t| t.strip);
            out.push(act(
                Label::Key("mixer.master"),
                radio(cur.is_none()),
                Choice::Route(None),
            ));
            if let Some(free) = p.first_free_strip() {
                out.push(act(
                    Label::Key("track.route_free"),
                    Check::None,
                    Choice::Route(Some(free)),
                ));
            }
            for s in &p.strips {
                out.push(act(
                    Label::Text(strip_entry(app, s.id)),
                    radio(cur == Some(s.id)),
                    Choice::Route(Some(s.id)),
                ));
            }
        }
        // r47:inserts — the master, the strips, then the interface's outputs grouped as the
        // input menu groups its inputs (ADR 0181 §7); a taken one names its strip.
        MenuId::Output(me) => {
            use crate::views::strip_outs::{self, Row, Target};
            for row in strip_outs::rows(app, me, app.engine.output_channel_count()) {
                match row {
                    Row::Band(text) => out.push(Entry {
                        label: Label::Text(text),
                        check: Check::None,
                        enabled: false,
                        band: true,
                        choice: None,
                        key: None,
                    }),
                    Row::Pick {
                        target,
                        label,
                        taken,
                        current,
                    } => {
                        let label = match target {
                            Target::Master => Label::Key("mixer.master"),
                            Target::Strip(s) => Label::Text(strip_entry(app, s)),
                            Target::Device(_) => Label::Text(label),
                        };
                        let mut e = act(label, radio(current), Choice::Output(target));
                        e.key = taken;
                        out.push(e);
                    }
                }
            }
        }
        MenuId::AddInsert(_) => {
            out.push(act(
                Label::Key("swap.menu.browse_effects"),
                Check::None,
                Choice::Browse,
            ));
            out.push(band("inspector.effects"));
            for kind in EffectKind::ALL.into_iter().filter(|k| k.offered()) {
                // r37:library — the older Reverb is not offered
                out.push(act(
                    Label::Key(kind.name_key()),
                    Check::None,
                    Choice::AddEffect(kind),
                ));
            }
        }
        MenuId::Hosting(t) => {
            let rows = crate::views::plugin_notice::menu_rows(
                app,
                crate::views::plugin_notice::Target::Instrument(t),
            );
            hosting_rows(rows, &mut out);
        }
        MenuId::HostedView(target) => view_rows(app, target, &mut out),
        MenuId::Expression(t) => {
            let now = p
                .track(t)
                .and_then(|t| t.instrument.external())
                .map(|x| x.expression);
            out.push(band("mpe.route"));
            let mut choices = vec![(None, "mpe.route.auto")];
            choices.extend(
                cantus_core::external::ExprRoute::ALL
                    .iter()
                    .map(|r| (Some(*r), r.label_key())),
            );
            for (r, key) in choices {
                out.push(act(
                    Label::Key(key),
                    radio(now == Some(r)),
                    Choice::Expression(r),
                ));
            }
        }
        // r42 fix-engine — how the hosted instrument is told the tuning (ADR 0156).
        MenuId::TuningBy(t) => {
            let now = p
                .track(t)
                .and_then(|t| t.instrument.external())
                .map(|x| x.tuning_by);
            out.push(band("tuning.by"));
            for by in cantus_core::external::TuningBy::ALL {
                out.push(act(
                    Label::Key(by.label_key()),
                    radio(now == Some(by)),
                    Choice::TuningBy(by),
                ));
            }
        }
        // r42:tuning-face — the track's tuning (ADR 0155).
        MenuId::Tuning(t) => {
            let cur = p.track(t).map(|t| match t.tuning {
                cantus_core::tuning::TrackTuning::Follow => 0u8,
                cantus_core::tuning::TrackTuning::Equal => 1,
                cantus_core::tuning::TrackTuning::Own { .. } => 2,
            });
            for (i, key) in [
                "tuning.track.follow",
                "tuning.track.equal",
                "tuning.track.own_menu",
            ]
            .into_iter()
            .enumerate()
            {
                out.push(act(
                    Label::Key(key),
                    radio(cur == Some(i as u8)),
                    Choice::Tuning(i as u8),
                ));
            }
        }
        MenuId::AutoMode(t) => {
            let cur = p.track(t).map(|t| t.auto_mode);
            for mode in cantus_core::AutoMode::ALL {
                out.push(act(
                    Label::Key(mode.label_key()),
                    radio(cur == Some(mode)),
                    Choice::AutoMode(mode),
                ));
            }
        }
        MenuId::Slot(strip, e) => {
            let Some(s) = p.effects_of(strip) else {
                return out;
            };
            let i = s.iter().position(|x| x.id == e).unwrap_or(0);
            let slot = s.get(i).filter(|x| x.id == e);
            if slot.is_some_and(|x| x.spec.kind.has_editor()) {
                out.push(act(Label::Key("eq.open"), Check::None, Choice::Open));
            }
            out.push(act(
                Label::Key("swap.menu.swap_effect"),
                Check::None,
                Choice::Swap,
            ));
            let mut up = act(Label::Key("effect.up"), Check::None, Choice::Up);
            up.enabled = i > 0;
            out.push(up);
            let mut down = act(Label::Key("effect.down"), Check::None, Choice::Down);
            down.enabled = i + 1 < s.len();
            out.push(down);
            let on = slot.is_some_and(|x| x.bypass);
            out.push(act(
                Label::Key("effect.bypass"),
                if on { Check::On } else { Check::Off },
                Choice::Bypass,
            ));
            // Round 43, `polish`: copied between strips (`inserts_clip`).
            let mut dup = act(
                Label::Key("inserts.menu.duplicate"),
                Check::None,
                Choice::Duplicate,
            );
            dup.enabled = s.len() < cantus_core::MAX_INSERTS;
            out.push(dup);
            out.push(act(
                Label::Key("inserts.menu.copy"),
                Check::None,
                Choice::CopyInsert,
            ));
            out.push(act(
                Label::Key("inserts.menu.copy_chain"),
                Check::None,
                Choice::CopyChain,
            ));
            let mut paste = act(
                Label::Key("inserts.menu.paste"),
                Check::None,
                Choice::PasteInserts,
            );
            paste.enabled = app.inserts_copied() > 0;
            out.push(paste);
            out.push(act(
                Label::Key("effect.remove"),
                Check::None,
                Choice::Remove,
            ));
            // MIDI learn: the insert's bypass and mix, as the mixer's menu offers them.
            let mut mapped = false;
            for (what, key) in [(0u8, "ctl.menu.bypass"), (1, "ctl.menu.mix")] {
                let m = app.is_mapped(&crate::controllers::slot_learn_target(e, what));
                mapped |= m;
                out.push(act(
                    Label::Key(key),
                    if m { Check::On } else { Check::Off },
                    Choice::LearnSlot(what),
                ));
            }
            if mapped {
                out.push(act(
                    Label::Key("ctl.menu.forget"),
                    Check::None,
                    Choice::ForgetSlot,
                ));
            }
            // A hosted plug-in: which editor it shows (ADR 0073), and where it runs (round
            // 29, ADR 0063).
            view_rows(
                app,
                crate::views::plugin_notice::Target::Insert(e),
                &mut out,
            );
            let rows = crate::views::plugin_notice::menu_rows(
                app,
                crate::views::plugin_notice::Target::Insert(e),
            );
            hosting_rows(rows, &mut out);
        }
        MenuId::Send(me, to) => {
            let on = p
                .strip(me)
                .and_then(|s| s.send_to(to))
                .is_some_and(|s| s.enabled);
            out.push(act(
                Label::Key("inspector.send_on"),
                if on { Check::On } else { Check::Off },
                Choice::SendToggle,
            ));
            let pre = p
                .strip(me)
                .and_then(|s| s.send_to(to))
                .is_some_and(|s| !s.tap.is_post());
            out.push(act(
                Label::Key("inspector.send_pre"),
                if pre { Check::On } else { Check::Off },
                Choice::SendPre,
            ));
            out.push(act(
                Label::Key("inspector.show_strip"),
                Check::None,
                Choice::ShowStrip(to),
            ));
            out.push(act(
                Label::Key("mixer.send_remove"),
                Check::None,
                Choice::SendRemove,
            ));
        }
        MenuId::Sidechain(me, e) => {
            let cur = p.effect(me, e).and_then(|x| x.sidechain);
            out.push(act(
                Label::Key("kit.inspector.none"),
                radio(cur.is_none()),
                Choice::Sidechain(None),
            ));
            for s in p
                .strips
                .iter()
                .filter(|s| s.id != me && !p.routing_would_cycle(s.id, Some(me)))
            {
                out.push(act(
                    Label::Text(strip_entry(app, s.id)),
                    radio(cur == Some(s.id)),
                    Choice::Sidechain(Some(s.id)),
                ));
            }
        }
        // r41:key-wiring — the strips the command would take (ADR 0154), as Fides's Input
        // card offers them.
        MenuId::TrackSidechain(t) => {
            let cur = p.track(t).and_then(|x| x.sidechain);
            out.push(act(
                Label::Key("kit.inspector.none"),
                radio(cur.is_none()),
                Choice::Sidechain(None),
            ));
            for s in p.strips.iter().filter(|s| p.can_key_track(t, s.id)) {
                out.push(act(
                    Label::Text(strip_entry(app, s.id)),
                    radio(cur == Some(s.id)),
                    Choice::Sidechain(Some(s.id)),
                ));
            }
        }
        MenuId::Wave(t, param) => {
            let cur = p
                .track(t)
                .and_then(|t| t.instrument.firmus())
                .map(|f| param.get(f));
            for w in Waveform::ALL {
                out.push(act(
                    Label::Key(w.label_key()),
                    radio(cur == Some(w.index() as f32)),
                    Choice::Wave(w),
                ));
            }
        }
        MenuId::PadVoice(t, pad) => {
            let cur = p
                .track(t)
                .and_then(|t| t.instrument.pulsus())
                .and_then(|k| k.pad(pad))
                .map(|p| p.voice);
            for v in PadVoice::ALL {
                out.push(act(
                    Label::Key(v.label_key()),
                    radio(cur == Some(v)),
                    Choice::Voice(v),
                ));
            }
        }
        MenuId::Choke(t, pad) => {
            let cur = p
                .track(t)
                .and_then(|t| t.instrument.pulsus())
                .and_then(|k| k.pad(pad))
                .map(|p| p.choke);
            for g in 0u8..=4 {
                let label = if g == 0 {
                    Label::Key("pad.none")
                } else {
                    Label::Text(crate::i18n::tf("pad.group", &[("n", &g)]))
                };
                out.push(act(label, radio(cur == Some(g)), Choice::Choke(g)));
            }
        }
        MenuId::AddPad(_) => {
            for v in PadVoice::ALL {
                out.push(act(
                    Label::Key(v.label_key()),
                    Check::None,
                    Choice::AddPad(v),
                ));
            }
        }
        MenuId::ClipLink(..) => {
            use super::track::LinkAct;
            use crate::keymap::Action;
            for (key, a, action) in [
                ("clip.select_linked", LinkAct::Select, Action::SelectLinked),
                ("clip.make_unique", LinkAct::MakeUnique, Action::MakeUnique),
                (
                    "links.inspector.link_to",
                    LinkAct::LinkTo(None),
                    Action::LinkTo,
                ),
            ] {
                let mut e = act(Label::Key(key), Check::None, Choice::Link(a));
                e.key = app.keymap.bindings_for(action).first().map(|b| b.display());
                out.push(e);
            }
        }
    }
    out
}

/// Show the open list, if any, under its field; run what is chosen.
pub fn show(st: &mut Inspector, app: &mut CantusApp, ui: &mut Ui, s: &Style) {
    let Some(open) = st.menu else {
        st.menu_seen = None;
        return;
    };
    let ctx = ui.ctx().clone();
    if st.menu_seen != Some(open.id) {
        st.menu_seen = Some(open.id);
        st.menu_pass = ctx.cumulative_pass_nr();
    }
    let entries = build(open.id, app);
    let items: Vec<Item<'_>> = entries
        .iter()
        .map(|e| {
            let label = match &e.label {
                Label::Key(k) => Src::Key(k),
                Label::Text(t) => Src::Str(t),
            };
            if e.band {
                Item::Band(label)
            } else {
                Item::Action {
                    label,
                    check: e.check,
                    shortcut: e.key.as_deref(),
                    submenu: false,
                    enabled: e.enabled,
                }
            }
        })
        .collect();
    // A list whose rows show keys is wide enough for the words and the keys.
    let keyed = entries.iter().any(|e| e.key.is_some());
    let width = open
        .anchor
        .width()
        .max(s.s(if keyed { 260.0 } else { 180.0 }));
    let inserts = |app: &CantusApp| match open.id {
        MenuId::AddInsert(sid) => app.project().effects_of(sid).map(|x| x.len()),
        _ => None,
    };
    let before = inserts(app);
    // r41:look — a field's list on the kit's sheet beside its field, never over it, scrolling
    // when long (`kit::menu::dropdown`); *Add insert* keeps its host's plug-in list under
    // its rows.
    let (clicks, sheet) = if let MenuId::AddInsert(strip) = open.id {
        let area = egui::Area::new(Id::new("inspector-menu"))
            .order(Order::Foreground)
            .fixed_pos(pos2(open.anchor.left(), open.anchor.bottom() + s.s(2.0)))
            .constrain(true)
            .show(&ctx, |ui| {
                let (_, clicks) = widgets::menu_list(ui, &items, width);
                // Plug-ins made to the market's standards (ADR 0019): the host's own list.
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(width - s.s(14.0));
                    crate::views::plugins::insert_menu(app, ui, strip);
                });
                clicks
            });
        (area.inner, area.response.rect)
    } else {
        let d = crate::kit::menu::dropdown(
            &ctx,
            Id::new("inspector-menu"),
            Order::Foreground,
            open.anchor,
            &items,
            width,
            |_, _| {},
        );
        (d.clicks, d.sheet)
    };
    let mut close = false;
    if let Some(i) = clicks.clicked {
        if let Some(c) = entries.get(i).and_then(|e| e.choice.clone()) {
            choose(st, app, open.id, c);
        }
        close = true;
    }
    // A plug-in chosen from the host's list was added there and then.
    if inserts(app) != before {
        close = true;
    }
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        close = true;
    }
    let elsewhere = ctx.input(|i| {
        i.pointer.any_click()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !sheet.contains(p) && !open.anchor.contains(p))
    });
    if elsewhere && ctx.cumulative_pass_nr() > st.menu_pass {
        close = true;
    }
    if close && st.menu.is_some_and(|m| m.id == open.id) {
        st.menu = None;
    }
}

fn choose(st: &mut Inspector, app: &mut CantusApp, id: MenuId, c: Choice) {
    match (id, c) {
        (MenuId::Panel, Choice::ResetWidth) => st.width = WIDTH,
        (MenuId::Panel, Choice::Collapse) => st.collapsed = true,
        (MenuId::Instrument(t), Choice::Instrument(spec)) => {
            let same = app.project().track(t).is_some_and(|x| {
                std::mem::discriminant(&x.instrument) == std::mem::discriminant(&*spec)
                    && x.instrument.native().map(|n| n.kind) == spec.native().map(|n| n.kind)
            });
            if !same {
                app.set_instrument(t, *spec);
            }
        }
        (MenuId::Route(t), Choice::Route(strip)) => {
            if app.project().track(t).map(|x| x.strip) != Some(strip) {
                app.route_track(t, strip);
            }
        }
        (MenuId::Output(me), Choice::Output(to)) => {
            if let Some(c) = crate::views::strip_outs::command(app.project(), me, to) {
                app.exec(c);
            }
        }
        (MenuId::AddInsert(strip), Choice::AddEffect(kind)) => app.add_effect(strip, kind),
        (MenuId::AddInsert(strip), Choice::Browse) => {
            app.open_picker(crate::picker::PickPurpose::AddEffect { strip })
        }
        (MenuId::HostedView(target), Choice::HostedView(a)) => {
            crate::hosted_view::run(app, target, a)
        }
        (MenuId::Expression(track), Choice::Expression(route)) => {
            app.exec(Command::SetInstrumentExpression { track, route });
        }
        // r42 fix-engine
        (MenuId::TuningBy(track), Choice::TuningBy(by)) => {
            let now = app
                .project()
                .track(track)
                .and_then(|t| t.instrument.external())
                .map(|x| x.tuning_by);
            if now != Some(by) {
                app.exec(Command::SetInstrumentTuningBy { track, by });
            }
        }
        (MenuId::Hosting(t), Choice::Hosting(a)) => crate::views::plugin_notice::run_menu(
            app,
            crate::views::plugin_notice::Target::Instrument(t),
            a,
        ),
        (MenuId::Slot(strip, e), c) => {
            let i = app
                .project()
                .effects_of(strip)
                .and_then(|s| s.iter().position(|x| x.id == e))
                .unwrap_or(0);
            match c {
                Choice::Open => app.open_effect_editor(strip, e),
                Choice::Swap => {
                    app.open_picker(crate::picker::PickPurpose::ReplaceEffect { strip, effect: e })
                }
                Choice::Up if i > 0 => {
                    app.exec(Command::MoveEffect {
                        strip,
                        effect: e,
                        index: i - 1,
                    });
                }
                Choice::Down => {
                    app.exec(Command::MoveEffect {
                        strip,
                        effect: e,
                        index: i + 1,
                    });
                }
                Choice::Bypass => {
                    let on = app.project().effect(strip, e).is_some_and(|x| x.bypass);
                    app.exec(Command::SetEffectBypass {
                        strip,
                        effect: e,
                        bypass: !on,
                    });
                }
                Choice::Remove => app.remove_effect(strip, e),
                Choice::Duplicate => app.duplicate_insert(strip, e),
                Choice::CopyInsert => app.copy_insert(strip, e),
                Choice::CopyChain => app.copy_chain(strip),
                Choice::PasteInserts => {
                    app.paste_inserts(strip);
                }
                Choice::LearnSlot(what) => {
                    app.learn_target(crate::controllers::slot_learn_target(e, what));
                }
                Choice::ForgetSlot => app.forget_slot(e),
                Choice::Hosting(a) => crate::views::plugin_notice::run_menu(
                    app,
                    crate::views::plugin_notice::Target::Insert(e),
                    a,
                ),
                Choice::HostedView(a) => {
                    crate::hosted_view::run(app, crate::views::plugin_notice::Target::Insert(e), a)
                }
                _ => {}
            }
        }
        (MenuId::Send(me, to), c) => match c {
            Choice::SendToggle => {
                if let Some(send) = app.project().strip(me).and_then(|s| s.send_to(to)).copied() {
                    app.set_strip_send(
                        me,
                        Send {
                            enabled: !send.enabled,
                            ..send
                        },
                    );
                    app.end_gesture();
                }
            }
            Choice::SendPre => {
                let tap = app
                    .project()
                    .strip(me)
                    .and_then(|s| s.send_to(to))
                    .map(|s| s.tap);
                if let Some(tap) = tap {
                    let next = if tap.is_post() {
                        cantus_core::SendTap::Pre
                    } else {
                        cantus_core::SendTap::Post
                    };
                    app.set_send_tap(me, to, next);
                }
            }
            Choice::ShowStrip(s) => {
                app.select_strip(s);
                app.inspector.follow(Subject::Strip(s));
            }
            Choice::SendRemove => app.remove_strip_send(me, to),
            _ => {}
        },
        (MenuId::Sidechain(strip, effect), Choice::Sidechain(source)) => {
            app.exec(Command::SetEffectSidechain {
                strip,
                effect,
                source,
            });
        }
        (MenuId::TrackSidechain(track), Choice::Sidechain(source)) => {
            app.exec(Command::SetTrackSidechain { track, source });
        }
        (MenuId::Wave(t, param), Choice::Wave(w)) => {
            app.exec(Command::SetInstrumentParam {
                track: t,
                param: param.into(),
                value: w.index() as f32,
            });
        }
        (MenuId::PadVoice(t, pad), Choice::Voice(v)) => {
            if let Some(c) = super::track::pad_cmd(app, t, pad, PadField::Voice, v.index() as f32) {
                app.exec(c);
            }
        }
        (MenuId::Choke(t, pad), Choice::Choke(g)) => {
            if let Some(c) = super::track::pad_cmd(app, t, pad, PadField::Choke, g as f32) {
                app.exec(c);
            }
        }
        (MenuId::AddPad(t), Choice::AddPad(v)) => app.add_pad(t, v),
        (MenuId::AutoMode(track), Choice::AutoMode(mode)) => {
            app.exec(Command::SetTrackAutoMode { track, mode });
        }
        // r42:tuning-face — follow, equal, or its own: the Tuning window for this track.
        (MenuId::Tuning(track), Choice::Tuning(m)) => {
            use crate::views::tuning::{self as tu, Target};
            use cantus_core::tuning::TrackTuning;
            match m {
                0 => {
                    tu::set_track_mode(app, track, TrackTuning::Follow);
                }
                1 => {
                    tu::set_track_mode(app, track, TrackTuning::Equal);
                }
                // Its own starts from what it plays now, then the window opens on it.
                _ => {
                    let own = app
                        .project()
                        .track(track)
                        .is_some_and(|t| matches!(t.tuning, TrackTuning::Own { .. }));
                    if !own {
                        let tuning = tu::tuning_of(app, Target::Track(track));
                        tu::set_track_mode(app, track, TrackTuning::Own { tuning });
                    }
                    tu::open(app, Target::Track(track));
                }
            }
        }
        (MenuId::ClipLink(t, c), Choice::Link(a)) => {
            // *Link to…* hangs from the row the menu hung from.
            let a = match a {
                super::track::LinkAct::LinkTo(None) => {
                    super::track::LinkAct::LinkTo(st.menu.map(|m| m.anchor.left_bottom()))
                }
                a => a,
            };
            super::track::apply_link(app, t, c, a);
        }
        _ => {}
    }
}

/// Which strip a track feeds, as a menu field with its list (the channel rack uses it).
pub fn route_picker(app: &mut CantusApp, ui: &mut Ui, id: TrackId, current: Option<StripId>) {
    let label = match current.and_then(|s| app.project().strip_number(s)) {
        Some(n) => crate::i18n::tf("track.route_strip", &[("n", &n)]),
        None => crate::i18n::t("mixer.master"),
    };
    let name = crate::i18n::t("track.route_tip");
    let (resp, _) = widgets::menu_field(ui, &label, false, false, &name, 96.0);
    let popup = egui::Popup::menu(&resp).id(Id::new(("insp-route-picker", id.0)));
    let entries = if popup.is_open() || resp.clicked() {
        build(MenuId::Route(id), app)
    } else {
        Vec::new()
    };
    let items: Vec<Item<'_>> = entries
        .iter()
        .map(|e| Item::Action {
            label: match &e.label {
                Label::Key(k) => Src::Key(k),
                Label::Text(t) => Src::Str(t),
            },
            check: e.check,
            shortcut: None,
            submenu: false,
            enabled: e.enabled,
        })
        .collect();
    let chosen = popup
        .show_fit(|ui| widgets::menu_list(ui, &items, 180.0).1.clicked)
        .and_then(|r| r.inner);
    if let Some(Choice::Route(strip)) = chosen
        .and_then(|i| entries.get(i))
        .and_then(|e| e.choice.clone())
    {
        if strip != current {
            app.route_track(id, strip);
        }
    }
}
