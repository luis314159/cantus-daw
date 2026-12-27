//! The desk's menus, drawn with the kit's `Menu` (FL 2026's rows, bands, check column,
//! chevrons) in a floating area, with one level of submenus and a swatch grid for colours.
//!
//! **A list is built when its menu opens, never before**: the old desk worked out every
//! strip's "send to" targets every frame for a `+` nobody had pressed (O(N³), 2.8 ms and
//! 8,064 allocations at 64 strips). Here the rows exist only while the menu shows.

use super::layout::{CableKindSel, CablePreset, CableScope, CableView, Colourful, Row, WidthMode};
use super::{in_selection, MixerView};
use crate::app::CantusApp;
use crate::keymap::Action;
use crate::kit::color::{safe_track, FillSize};
use crate::kit::menu::{self as kmenu, Check, Item};
use crate::kit::text::{self, Role, Src, Text};
use crate::kit::{Fill, Style};
use crate::routing_actions::{level_text, ReturnKind};
use cantus_core::routing::{Route, RouteKind};
use cantus_core::{
    Color, Command, Dock, EffectId, EffectKind, GroupId, PanLaw, Send, SendTap, StripId, TrackId,
    MAX_INSERTS,
};
use egui::{pos2, vec2, Id, Pos2, Rect, Sense};

#[path = "mixer_snap.rs"] // r36:mix
mod snap_menu; // r36:mix - snapshots and VCAs in the menus (ADR 0093)

/// Which menu is open.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Menu {
    /// The title row's snapshots (round 36). // r36:mix
    Snapshots, // r36:mix
    /// The desk's ▸ menu: width, rows, view, mix.
    Desk,
    /// A strip's menu (right-click on its number or name).
    Strip(StripId),
    /// A group separator's menu.
    Group(GroupId),
    /// Where the selected strip goes: its output and its sends.
    Route(StripId),
    /// The route from the selected strip to this one (right-click on a send arrow).
    Arrow(StripId),
    Takes,
    /// What to put in an empty insert slot.
    AddEffect(StripId),
    /// A loaded insert slot.
    Slot(StripId, EffectId),
    /// The master's menu (right-click on its number or name): its chain (ADR 0026).
    Master,
    /// The cable view's options (the key beside the title row's *Off · Selected · All*):
    /// whose cables, which kinds, how much detail, the quick views.
    Cables,
    /// r50:desk — how a strip's inputs are heard (right-click on its headphones).
    Monitor(StripId),
}

/// A submenu, opened from a row with a chevron.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Sub {
    Width,
    Rows,
    Colourful,
    PanLaw,
    Colors(ColorOf),
    Output(StripId),
    SendTo(StripId),
    Duck(StripId),
    Dock(StripId),
    Group(StripId),
    AddEffect(StripId),
    /// The device input of the strip's recording track (FL's mixer input; ADR 0025).
    Input(StripId),
    /// r46:input-well - *Add inputs…*: ticks, then one strip and track each (ADR 0176 §6).
    AddInputs,
    /// The cable view's options (the rows of the title row's options key, which gives
    /// way on a narrow desk).
    Cables,
    /// One mixer snapshot's actions (round 36, ADR 0093). // r36:mix
    Snap(cantus_core::mix_snap::MixSnapId), // r36:mix
    /// The VCAs a strip follows, and a group's. // r36:mix
    Vca(StripId), // r36:mix
    GroupVca(GroupId), // r36:mix
    /// A strip's own pan law, or the project's (ADR 0100 §3). // r37:drums
    StripLaw(StripId), // r37:drums
    /// r50:desk — how the strip's inputs are heard.
    Monitor(StripId),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum ColorOf {
    Strip(StripId),
    Group(GroupId),
}

/// What a row does.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Act {
    /// Add a strip to an instrument's band, or take it out (r40:tymp-ui, schema 70).
    Attach(StripId, Option<cantus_core::TrackId>),
    /// One of the effects inserted last, by its place in the recent list. // r39:ux-b
    InsertRecent(StripId, u8),
    /// A snapshot or VCA action (round 36, ADR 0093). // r36:mix
    Mix(snap_menu::MixAct), // r36:mix
    /// The mastering assistant's panel (round 34, ADR 0084). // r34:listen
    MasteringAssistant, // r34:listen
    /// Automate a strip's (or the master's) volume (0), pan (1) or width (2) (ADR 0027).
    Automate(StripId, u8),
    /// *Modulate…* the strip's (or the master's) volume, pan or width (ADR 0057).
    Modulate(StripId, u8),
    Rename(StripId),
    RenameGroup(GroupId),
    Color(ColorOf, Option<Color>),
    Solo(StripId),
    Mute(StripId),
    /// r50:desk
    Monitor(StripId, cantus_core::MonitorMode),
    Mono(StripId),
    RouteHere(StripId),
    SendHere(StripId),
    /// r45:looks - *Sidechain the selected strips to this one* (ADR 0177 section 6).
    KeyHere(StripId),
    /// r45:looks - *This strip to the selected ones*.
    KeyThere(StripId),
    Submix(StripId),
    RouteTrack(TrackId, StripId),
    Duck(StripId, StripId),
    Dock(StripId, Dock),
    GroupNew(StripId),
    GroupJoin(StripId, GroupId),
    GroupLeave(StripId),
    Move(StripId, i32),
    Remove(StripId),
    GroupSelect(GroupId),
    GroupDissolve(GroupId),
    Output(StripId, Option<StripId>),
    /// r47:inserts — the strip straight into one of the interface's outputs (ADR 0181 §7).
    DeviceOut(StripId, cantus_core::DeviceOut),
    ToggleSend(StripId, StripId),
    SendOnOff(StripId, StripId),
    Width(WidthMode),
    /// r51:auto — a docked desk's width left to the strips there are.
    WidthAuto,
    Row(Row),
    Colourful(Colourful),
    /// The insert panel at the desk's right (r37:finish).
    InsertsPanel,
    Wave,
    ResetRatio,
    PanLaw(PanLaw),
    UnmuteAll,
    SoloOff,
    AddStrip,
    AddEffect(StripId, EffectKind),
    /// Round 20: the device picker — every effect for this strip, or a swap in place.
    BrowseEffects(StripId),
    SwapEffect(StripId, EffectId),
    OpenEffect(StripId, EffectId),
    /// A hosted insert's *Reload plug-in* and where it runs (round 29, review #17).
    Hosting(EffectId, crate::views::plugin_notice::MenuAct),
    /// Which editor a hosted insert shows, and its default (ADR 0073).
    HostedView(EffectId, crate::hosted_view::ViewAct),
    Bypass(StripId, EffectId, bool),
    MoveEffect(StripId, EffectId, usize),
    RemoveEffect(StripId, EffectId),
    // Round 43, `polish` (`inserts_clip`): copy and paste between strips.
    CopyInsert(StripId, EffectId),
    DuplicateInsert(StripId, EffectId),
    CopyChain(StripId),
    PasteInserts(StripId),
    /// The master's whole chain in or out.
    MasterFx(bool),
    /// A strip's whole chain in or out.
    FxOn(StripId, bool),
    Reveal(usize),
    StopTake,
    /// The strip's recording track takes this input (first channel, stereo), or none.
    Input(StripId, Option<(u16, bool)>),
    /// r46:input-well - *Channels & routing…* from the input menu.
    InputRouting(StripId),
    /// r46:input-well - tick or untick an input in *Add inputs…* (the list stays open).
    TickInput(u16, bool),
    /// r46:input-well - *Add n audio tracks*.
    AddInputs,
    /// Arm or disarm the strip's tracks that have an input.
    Arm(StripId),
    /// Record what leaves the strip's fader (the take recorder), for a strip whose record
    /// dot arms its input.
    Capture(StripId),
    /// Round 25: *New return ▸* from a *Send to* list — the strip (and the selection it is
    /// in) sending into a new return.
    NewReturn(StripId, ReturnKind),
    /// The strip's route menu (*Where it goes…*, the route menu's key).
    RouteMenu(StripId),
    /// One of the strip's routes: its own menu (`views::route_menu`).
    OpenRoute(Route),
    /// The cable view's options (ADR 0043 §7): whose cables, a kind shown or hidden,
    /// the send levels, the outputs into the master, a quick view.
    CableScope(CableScope),
    CableKind(CableKindSel),
    CableLevels,
    CableMaster,
    /// The hovered strip's cables, beside the selection's (off by default, round 43).
    CableHover,
    /// "Show all": every strip's cables, faint, the selection's lit (round 39).
    CableShowAll,
    CablePreset(CablePreset),
    /// How the cables are drawn: Patch, Flow or Subway (r39:el-cables; a setting).
    CableStyle(Option<crate::settings::CableStyle>),
    /// Freeze the strip, or unfreeze what holds it (round 29, ADR 0064).
    Freeze(StripId),
    /// Bounce the whole strip in place.
    Bounce(StripId),
    /// Round 29 (ADR 0062): learn a controller for a strip's (or the master's) volume (0),
    /// pan (1), width (2), mute (3) or solo (4).
    Learn(StripId, u8),
    /// Learn a controller for an insert's bypass (0) or mix (1).
    LearnSlot(EffectId, u8),
    /// Forget every controller of the strip's (or the master's) controls.
    ForgetStrip(StripId),
    /// Forget the controllers of an insert's bypass and mix.
    ForgetSlot(EffectId),
    /// The master's automation mode (round 31, ADR 0068).
    MasterAutoMode(cantus_core::AutoMode),
    /// A kit's pads each on a strip of their own, or back on the kit (ADR 0100). // r37:drums
    SplitKit(cantus_core::TrackId), // r37:drums
    MergeKit(cantus_core::TrackId), // r37:drums
    /// A strip's own pan law (`None`: the project's). // r37:drums
    StripLaw(StripId, Option<PanLaw>), // r37:drums
}

impl Act {
    /// A switch that keeps its menu open, so several are set in one visit while the band
    /// redraws under it (the cable options; a quick view closes it).
    fn keeps_open(self) -> bool {
        matches!(
            self,
            Act::CableScope(_)
                | Act::CableKind(_)
                | Act::CableLevels
                | Act::CableMaster
                | Act::CableHover
                | Act::CableShowAll
                | Act::CableStyle(_)
                | Act::TickInput(..) // r46:input-well
        )
    }
}

/// A row's words.
enum Label {
    Key(&'static str),
    Own(String),
}

enum Then {
    Act(Act),
    Sub(Sub),
    Nothing,
}

enum Kind {
    Action,
    Band,
    Separator,
}

/// One row of a menu being built.
struct Entry {
    kind: Kind,
    label: Label,
    check: Check,
    shortcut: Option<String>,
    enabled: bool,
    then: Then,
    /// r46:input-well - an input another strip records from: the quiet ink, still choosable.
    taken: bool,
}

impl Entry {
    fn act(label: Label, act: Act) -> Entry {
        Entry {
            kind: Kind::Action,
            label,
            check: Check::None,
            shortcut: None,
            enabled: true,
            then: Then::Act(act),
            taken: false, // r46:input-well
        }
    }

    fn sub(label: Label, sub: Sub) -> Entry {
        Entry {
            then: Then::Sub(sub),
            ..Entry::act(label, Act::AddStrip)
        }
    }

    fn band(key: &'static str) -> Entry {
        Entry {
            kind: Kind::Band,
            then: Then::Nothing,
            ..Entry::act(Label::Key(key), Act::AddStrip)
        }
    }

    fn separator() -> Entry {
        Entry {
            kind: Kind::Separator,
            then: Then::Nothing,
            ..Entry::act(Label::Key(""), Act::AddStrip)
        }
    }

    fn check(mut self, c: Check) -> Entry {
        self.check = c;
        self
    }

    fn enabled(mut self, on: bool) -> Entry {
        self.enabled = on;
        self
    }

    fn shortcut(mut self, s: String) -> Entry {
        if !s.is_empty() {
            self.shortcut = Some(s);
        }
        self
    }
}

fn on(b: bool) -> Check {
    if b {
        Check::On
    } else {
        Check::Off
    }
}

fn radio(b: bool) -> Check {
    Check::Radio(b)
}

/// The open menu and submenu.
#[derive(Debug, Default)]
pub(super) struct Popups {
    open: Option<(Menu, Pos2)>,
    sub: Option<(Sub, Pos2, usize)>,
    /// Opened this frame: the click that opened it must not close it.
    fresh: bool,
    serial: u64,
    /// The key that opened it (the cable options' key): a press on it is the key's to
    /// toggle the menu, not a click elsewhere that closes it.
    anchor: Option<Rect>,
}

impl Popups {
    pub fn open(&mut self, m: Menu, at: Pos2) {
        self.open = Some((m, at));
        self.sub = None;
        self.fresh = true;
        self.anchor = None;
        self.serial = self.serial.wrapping_add(1);
    }

    /// Open `m` from a key at `key` (a second click on the key closes it again).
    pub fn open_from(&mut self, m: Menu, at: Pos2, key: Option<Rect>) {
        self.open(m, at);
        self.anchor = key;
    }

    pub fn is_open(&self, m: Menu) -> bool {
        self.open.is_some_and(|(o, _)| o == m)
    }

    /// r51:auto — whether any menu of the desk is open.
    pub fn any(&self) -> bool {
        self.open.is_some()
    }

    pub fn close(&mut self) {
        self.open = None;
        self.sub = None;
    }
}

/// A strip as a menu row says it: "3 · Bass", or "3".
fn strip_label(v: &MixerView, app: &CantusApp, index: usize) -> String {
    let name = v.desk.name(app, index);
    if name.is_empty() {
        (index + 1).to_string()
    } else {
        format!("{} \u{b7} {name}", index + 1)
    }
}

/// The strips a strip-level operation acts on: the selection when the strip is in it.
fn targets(app: &CantusApp, id: StripId) -> Vec<StripId> {
    if in_selection(app, id) {
        app.strip_selection()
    } else {
        vec![id]
    }
}

/// The rows of a menu, built now that it is open.
fn entries(v: &MixerView, app: &CantusApp, m: Menu) -> Vec<Entry> {
    let p = app.project();
    let mut e = Vec::new();
    match m {
        Menu::Desk => {
            e.push(Entry::sub(Label::Key("mixer.menu.width"), Sub::Width));
            e.push(Entry::sub(Label::Key("mixer.menu.rows"), Sub::Rows));
            e.push(Entry::sub(
                Label::Key("mixer.menu.colourful"),
                Sub::Colourful,
            ));
            e.push(Entry::sub(Label::Key("mixer.pan_law"), Sub::PanLaw));
            e.push(Entry::sub(Label::Key("cables.menu.options"), Sub::Cables));
            e.push(Entry::separator());
            e.push(
                Entry::act(Label::Key("mixer.menu.inserts_panel"), Act::InsertsPanel)
                    .check(on(v.prefs.current.inserts)),
            );
            e.push(
                Entry::act(Label::Key("mixer.wave"), Act::Wave)
                    .check(on(app.settings.mixer_meter_wave))
                    .shortcut(app.keymap.display_for(Action::ToggleMeterWave)),
            );
            e.push(Entry::act(
                Label::Key("mixer.menu.reset_ratio"),
                Act::ResetRatio,
            ));
            e.push(Entry::separator());
            e.push(Entry::act(Label::Key("mixer.add_strip"), Act::AddStrip));
            e.push(Entry::sub(
                Label::Key("input_well.add_inputs"),
                Sub::AddInputs,
            )); // r46:input-well
            e.push(Entry::act(
                Label::Key("mix.vca.add"), // r36:mix
                Act::Mix(snap_menu::MixAct::NewVca(None)),
            ));
            e.push(
                Entry::act(Label::Key("mixer.unmute_all"), Act::UnmuteAll)
                    .enabled(v.desk.any_muted),
            );
            e.push(Entry::act(Label::Key("mixer.solo_off"), Act::SoloOff).enabled(v.desk.any_solo));
        }
        Menu::Strip(id) => {
            let Some(index) = p.strip_index(id) else {
                return e;
            };
            let s = &p.strips[index];
            e.push(Entry::act(Label::Key("mixer.menu.rename"), Act::Rename(id)));
            automate_entries(id, &mut e);
            learn_entries(app, id, &mut e);
            e.push(Entry::sub(
                Label::Key("mixer.menu.color"),
                Sub::Colors(ColorOf::Strip(id)),
            ));
            e.push(Entry::separator());
            e.push(Entry::act(Label::Key("track.solo_tip"), Act::Solo(id)).check(on(s.soloed)));
            e.push(Entry::act(Label::Key("track.mute_tip"), Act::Mute(id)).check(on(s.muted)));
            e.push(Entry::act(Label::Key("track.mono"), Act::Mono(id)).check(on(s.width <= 0.005)));
            // r39:ux-b — *Add effect ▸* near the top, where a strip's daily work is: the
            // picker and the effects inserted last a click away (ADR 0110). It was at the
            // menu's foot, below the window's bottom at 1600 × 900.
            if !app.project().is_vca(id) {
                // Round 43, `polish`: copying and pasting the chain live at the head of this
                // submenu, so the strip's menu keeps its foot on a 900-high window.
                e.push(Entry::sub(Label::Key("effect.add"), Sub::AddEffect(id)));
            }
            snap_menu::strip_rows(app, id, &mut e); // r36:mix
                                                    // r46:input-well - the input on every strip that can record (ADR 0176): an empty
                                                    // strip's makes an audio track there.
            let can_input =
                crate::views::input_well::of(p, id).kind != crate::views::input_well::Kind::Never;
            if can_input && p.tracks_on_strip(id).next().is_none() {
                e.push(Entry::band("rec.recording"));
                e.push(Entry::sub(Label::Key("rec.input"), Sub::Input(id)));
            }
            if p.tracks_on_strip(id).next().is_some() {
                // Recording (ADR 0025): the input, arm, and the mix take for a strip whose
                // record dot now arms.
                let (inputs, armed) = rec_state(app, id);
                e.push(Entry::band("rec.recording"));
                if can_input {
                    e.push(Entry::sub(Label::Key("rec.input"), Sub::Input(id)));
                    // r46:input-well
                }
                e.push(
                    Entry::act(Label::Key("rec.arm"), Act::Arm(id))
                        .check(on(armed))
                        .enabled(inputs),
                );
                if inputs {
                    e.push(Entry::sub(Label::Key("rec.monitor"), Sub::Monitor(id))); // r50:desk
                    e.push(
                        Entry::act(Label::Key("rec.capture_strip"), Act::Capture(id))
                            .check(on(app.capturing(cantus_engine::CaptureTarget::Strip(id)))),
                    );
                }
            }
            // Freeze and bounce in place (round 29, ADR 0064).
            e.push(Entry::band("freeze.menu.band"));
            let held = app.freeze_holding_strip(id);
            e.push(Entry::act(
                Label::Key(if held.is_some() {
                    "freeze.menu.unfreeze_strip"
                } else {
                    "freeze.menu.freeze_strip"
                }),
                Act::Freeze(id),
            ));
            e.push(
                Entry::act(Label::Key("bounce.menu.strip"), Act::Bounce(id))
                    .enabled(crate::bounce::strip_plan(app, id).is_ok()),
            );
            // r37:drums — the strip's own pan law, said when it has one (ADR 0100 §3); a VCA
            // has no audio to place.
            let own = app.project().strip(id).and_then(|s| s.pan_law);
            let vca = app.project().is_vca(id);
            if !vca {
                e.push(Entry::sub(
                    match own {
                        Some(_) => Label::Key("padout.law.own"),
                        None => Label::Key("padout.law.project"),
                    },
                    Sub::StripLaw(id),
                ));
            }
            // r37:drums — a kit's strip, or a pad's: split the kit to strips, merge it back.
            if let Some(kit) = app.kit_on_strip(id) {
                e.push(Entry::band("padout.menu.band"));
                e.push(
                    Entry::act(Label::Key("padout.menu.split"), Act::SplitKit(kit))
                        .enabled(cantus_core::padout::can_split(app.project(), kit)),
                );
                e.push(
                    Entry::act(Label::Key("padout.menu.merge"), Act::MergeKit(kit))
                        .enabled(cantus_core::padout::can_merge(app.project(), kit)),
                );
            }
            e.push(Entry::band("mixer.menu.routing"));
            e.push(
                Entry::act(Label::Key("routing.menu.where"), Act::RouteMenu(id)).shortcut(
                    super::drag::route_key(app)
                        .map(|k| k.display())
                        .unwrap_or_default(),
                ),
            );
            e.push(Entry::sub(Label::Key("mixer.menu.output"), Sub::Output(id)));
            e.push(Entry::sub(
                Label::Key("mixer.menu.send_to"),
                Sub::SendTo(id),
            ));
            let selection = app.strip_selection();
            let others = selection.iter().any(|s| *s != id);
            e.push(
                Entry::act(Label::Key("mixer.menu.route_here"), Act::RouteHere(id)).enabled(others),
            );
            e.push(
                Entry::act(Label::Key("mixer.menu.send_here"), Act::SendHere(id)).enabled(others),
            );
            // r45:looks - FL's *Sidechain* rows, both ways (ADR 0177 section 6).
            e.push(Entry::act(Label::Key("looks.menu.key_here"), Act::KeyHere(id)).enabled(others));
            e.push(
                Entry::act(Label::Key("looks.menu.key_there"), Act::KeyThere(id))
                    .enabled(others && !id.is_master()),
            );
            // ADR 0147: the selection (or this strip alone) to a new bus, in one step.
            e.push(
                Entry::act(Label::Key("routing.menu.new_bus"), Act::Submix(id))
                    .shortcut(app.keymap.display_for(Action::RouteToNewBus)),
            );
            if let Some(track) = app.selected_track.and_then(|t| p.track(t)) {
                e.push(
                    Entry::act(
                        Label::Own(crate::i18n::tf(
                            "mixer.menu.route_track",
                            &[("track", &track.name)],
                        )),
                        Act::RouteTrack(track.id, id),
                    )
                    .enabled(track.strip != Some(id)),
                );
            }
            e.push(Entry::sub(Label::Key("comp.duck.menu"), Sub::Duck(id)));
            route_entries(app, id, &mut e);
            e.push(Entry::band("master.menu.effects"));
            e.push(
                Entry::act(
                    Label::Key("master.menu.fx_on"),
                    Act::FxOn(id, !s.fx_enabled),
                )
                .check(on(s.fx_enabled))
                .enabled(!s.effects.is_empty()),
            );
            e.push(Entry::band("mixer.menu.desk"));
            e.push(Entry::sub(Label::Key("mixer.menu.dock"), Sub::Dock(id)));
            e.push(Entry::sub(Label::Key("mixer.menu.group"), Sub::Group(id)));
            // r40:tymp-ui — a strip fed only by an instrument's family (its bus, a parallel
            // compression) can join that family's band (schema 70), and leave it.
            match s.attached.and_then(|t| p.track(t)) {
                Some(t) => e.push(Entry::act(
                    Label::Own(crate::i18n::tf("inst_mixer.detach", &[("name", &t.name)])),
                    Act::Attach(id, None),
                )),
                None => {
                    if let Some(t) = p
                        .tracks
                        .iter()
                        .find(|t| crate::views::mixer::group::fed_only_by(p, id, t.id))
                    {
                        e.push(Entry::act(
                            Label::Own(crate::i18n::tf("inst_mixer.attach", &[("name", &t.name)])),
                            Act::Attach(id, Some(t.id)),
                        ));
                    }
                }
            }
            let last = p.strips.len().saturating_sub(1);
            e.push(
                Entry::act(Label::Key("mixer.menu.move_left"), Act::Move(id, -1))
                    .enabled(index > 0)
                    .shortcut(app.keymap.display_for(Action::MoveStripLeft)),
            );
            e.push(
                Entry::act(Label::Key("mixer.menu.move_right"), Act::Move(id, 1))
                    .enabled(index < last)
                    .shortcut(app.keymap.display_for(Action::MoveStripRight)),
            );
            let in_use = p.tracks_on_strip(id).next().is_some()
                || p.strips.iter().any(|s| s.feeds().any(|to| to == id));
            e.push(Entry::act(Label::Key("mixer.menu.remove"), Act::Remove(id)).enabled(!in_use));
        }
        Menu::Group(g) => {
            e.push(Entry::act(
                Label::Key("mixer.menu.rename"),
                Act::RenameGroup(g),
            ));
            e.push(Entry::sub(
                Label::Key("mixer.menu.color"),
                Sub::Colors(ColorOf::Group(g)),
            ));
            e.push(Entry::separator());
            e.push(Entry::sub(
                Label::Key("mix.menu.group_vca"),
                Sub::GroupVca(g),
            )); // r36:mix
            e.push(Entry::act(
                Label::Key("mixer.group.select"),
                Act::GroupSelect(g),
            ));
            e.push(Entry::act(
                Label::Key("mixer.group.dissolve"),
                Act::GroupDissolve(g),
            ));
        }
        Menu::Route(id) => {
            sub_entries(v, app, Sub::Output(id), &mut e);
            sub_entries(v, app, Sub::SendTo(id), &mut e);
        }
        Menu::Arrow(to) => {
            let Some(sel) = app.selected_strip.and_then(|s| p.strip(s)) else {
                return e;
            };
            let loops = p
                .strip_index(to)
                .and_then(|i| v.desk.would_cycle.get(i).copied())
                .unwrap_or(true);
            let send = sel.send_to(to);
            e.push(
                Entry::act(
                    Label::Key("mixer.menu.send_here_one"),
                    Act::ToggleSend(sel.id, to),
                )
                .check(on(send.is_some()))
                .enabled(send.is_some() || !loops),
            );
            if let Some(send) = send {
                e.push(
                    Entry::act(Label::Key("mixer.menu.send_on"), Act::SendOnOff(sel.id, to))
                        .check(on(send.enabled)),
                );
            }
            // r47:inserts — a strip on a device output is on neither.
            let direct = sel.device_out.is_some();
            let here = sel.output == Some(to) && !direct;
            e.push(
                Entry::act(
                    Label::Key("mixer.menu.route_only"),
                    Act::Output(sel.id, Some(to)),
                )
                .check(radio(here))
                .enabled(here || !loops),
            );
            e.push(
                Entry::act(
                    Label::Key("mixer.menu.route_master"),
                    Act::Output(sel.id, None),
                )
                .check(radio(sel.output.is_none() && !direct)),
            );
        }
        Menu::Takes => {
            if app.mix_recorder.status().is_some() {
                e.push(Entry::act(Label::Key("take.stop_tip"), Act::StopTake));
                e.push(Entry::separator());
            }
            for (i, take) in app.mix_recorder.takes.iter().enumerate().rev() {
                e.push(Entry::act(
                    Label::Own(format!(
                        "{}  \u{b7}  {:.1} s  \u{b7}  {:.1} dB",
                        take.label,
                        take.seconds,
                        cantus_core::linear_to_db(take.peak)
                    )),
                    Act::Reveal(i),
                ));
            }
        }
        Menu::AddEffect(id) => sub_entries(v, app, Sub::AddEffect(id), &mut e),
        Menu::Master => {
            let m = &p.master;
            automate_entries(StripId::MASTER, &mut e);
            // How the master's automation is written (round 31, ADR 0068).
            e.push(Entry::band("automodes.mode"));
            for mode in cantus_core::AutoMode::ALL {
                e.push(
                    Entry::act(Label::Key(mode.label_key()), Act::MasterAutoMode(mode))
                        .check(radio(m.auto_mode == mode)),
                );
            }
            learn_entries(app, StripId::MASTER, &mut e);
            e.push(Entry::band("master.menu.effects"));
            e.push(Entry::sub(
                Label::Key("effect.add"),
                Sub::AddEffect(StripId::MASTER),
            ));
            e.push(
                Entry::act(
                    Label::Key("master.menu.fx_on"),
                    Act::MasterFx(!m.fx_enabled),
                )
                .check(on(m.fx_enabled))
                .enabled(!m.effects.is_empty()),
            );
            e.push(Entry::act(
                Label::Key("listen.panel.open"),
                Act::MasteringAssistant,
            )); // r34:listen
            e.push(Entry::separator());
            e.push(Entry::sub(Label::Key("mixer.pan_law"), Sub::PanLaw));
        }
        Menu::Cables => sub_entries(v, app, Sub::Cables, &mut e),
        Menu::Monitor(id) => {
            let title = super::monitor::heading(p, id);
            e.push(Entry {
                label: Label::Own(title),
                ..Entry::band("rec.monitor")
            });
            monitor_entries(app, id, &mut e);
        }
        Menu::Snapshots => snap_menu::entries(v, app, &mut e), // r36:mix
        Menu::Slot(id, fx) => {
            let Some(s) = p.effects_of(id) else {
                return e;
            };
            let Some(i) = s.iter().position(|x| x.id == fx) else {
                return e;
            };
            let bypass = s[i].bypass;
            e.push(Entry::act(
                Label::Key("mixer.menu.open_editor"),
                Act::OpenEffect(id, fx),
            ));
            e.push(Entry::act(
                Label::Key("swap.menu.swap_effect"),
                Act::SwapEffect(id, fx),
            ));
            e.push(
                Entry::act(Label::Key("effect.bypass"), Act::Bypass(id, fx, !bypass))
                    .check(on(bypass)),
            );
            // MIDI learn (round 29, ADR 0062): the insert's bypass and mix.
            let mut mapped = false;
            for (what, key) in [(0u8, "ctl.menu.bypass"), (1, "ctl.menu.mix")] {
                let m = app.is_mapped(&crate::controllers::slot_learn_target(fx, what));
                mapped |= m;
                e.push(Entry::act(Label::Key(key), Act::LearnSlot(fx, what)).check(on(m)));
            }
            if mapped {
                e.push(Entry::act(
                    Label::Key("ctl.menu.forget"),
                    Act::ForgetSlot(fx),
                ));
            }
            e.push(
                Entry::act(
                    Label::Key("effect.up"),
                    Act::MoveEffect(id, fx, i.saturating_sub(1)),
                )
                .enabled(i > 0),
            );
            e.push(
                Entry::act(Label::Key("effect.down"), Act::MoveEffect(id, fx, i + 1))
                    .enabled(i + 1 < s.len()),
            );
            e.push(Entry::separator());
            e.push(
                Entry::act(
                    Label::Key("inserts.menu.duplicate"),
                    Act::DuplicateInsert(id, fx),
                )
                .enabled(s.len() < cantus_core::MAX_INSERTS),
            );
            e.push(Entry::act(
                Label::Key("inserts.menu.copy"),
                Act::CopyInsert(id, fx),
            ));
            e.push(Entry::act(
                Label::Key("inserts.menu.copy_chain"),
                Act::CopyChain(id),
            ));
            e.push(
                Entry::act(Label::Key("inserts.menu.paste"), Act::PasteInserts(id))
                    .enabled(app.inserts_copied() > 0),
            );
            e.push(Entry::separator());
            e.push(Entry::act(
                Label::Key("effect.remove"),
                Act::RemoveEffect(id, fx),
            ));
            // A hosted plug-in: *Reload plug-in* while it is stopped, and where it runs
            // (round 29, review #17, #33), as the inspector's menu has them.
            hosting_entries(app, fx, &mut e);
        }
    }
    e
}

/// A hosted insert's rows: *Reload plug-in* (under its own band) while it is stopped,
/// then *Runs*.
fn hosting_entries(app: &CantusApp, fx: EffectId, e: &mut Vec<Entry>) {
    use crate::views::plugin_notice::{menu_rows, MenuAct, Target};
    // Which editor it shows (ADR 0073): its own window | Cantus's view, and the default.
    let views = crate::hosted_view::menu_rows(app, Target::Insert(fx));
    if !views.is_empty() {
        e.push(Entry::separator());
        e.push(Entry::band("hostedview.band"));
        for r in views {
            let entry = Entry::act(Label::Key(r.label_key), Act::HostedView(fx, r.act));
            e.push(entry.check(if r.radio { radio(r.on) } else { on(r.on) }));
        }
    }
    let rows = menu_rows(app, Target::Insert(fx));
    if rows.is_empty() {
        return;
    }
    e.push(Entry::separator());
    let mut banded = false;
    for (label, on, a) in rows {
        if a == MenuAct::Reload {
            e.push(Entry::band("isolation.slot.stopped_band"));
        } else if !banded {
            banded = true;
            e.push(Entry::band("isolation.slot.band"));
        }
        let entry = Entry::act(Label::Own(label), Act::Hosting(fx, a));
        e.push(match on {
            Some(b) => entry.check(radio(b)),
            None => entry,
        });
    }
}

/// The rows of a submenu (and of the menus made of them).
fn sub_entries(v: &MixerView, app: &CantusApp, sub: Sub, e: &mut Vec<Entry>) {
    let p = app.project();
    let prefs = v.prefs.current;
    match sub {
        Sub::Colors(_) => {}
        Sub::Snap(id) => snap_menu::snap_entries(v, app, id, e), // r36:mix
        Sub::Vca(id) => snap_menu::vca_entries(app, id, e),      // r36:mix
        Sub::Monitor(id) => monitor_entries(app, id, e),         // r50:desk
        Sub::GroupVca(g) => snap_menu::group_entries(app, g, e), // r36:mix
        Sub::Cables => {
            let o = v.prefs.current.cable_opts;
            // r39:el-mixer — the owner's option C with B on demand: the header's key shows
            // the selection's cables; every strip's here.
            e.push(
                Entry::act(Label::Key("cables.show_all"), Act::CableShowAll).check(on(v
                    .prefs
                    .current
                    .cables
                    == CableView::All)),
            );
            // r39:el-cables — the cables' look, a setting of this machine (also in
            // Settings ▸ Appearance).
            e.push(Entry::band("cables.style"));
            let chosen = app.settings.cable_style;
            for st in crate::settings::CableStyle::ALL {
                e.push(
                    Entry::act(Label::Key(st.key()), Act::CableStyle(Some(st)))
                        .check(radio(chosen == Some(st))),
                );
            }
            // None chosen: the theme's own (a future theme may bring its own look).
            e.push(
                Entry::act(Label::Key("cables.style.theme"), Act::CableStyle(None))
                    .check(radio(chosen.is_none())),
            );
            e.push(Entry::band("cables.menu.scope"));
            for sc in CableScope::ALL {
                e.push(
                    Entry::act(Label::Key(sc.key()), Act::CableScope(sc))
                        .check(radio(o.scope == sc)),
                );
            }
            e.push(Entry::band("cables.menu.kinds"));
            for k in CableKindSel::ALL {
                e.push(Entry::act(Label::Key(k.key()), Act::CableKind(k)).check(on(o.shows(k))));
            }
            e.push(Entry::band("cables.menu.detail"));
            e.push(
                Entry::act(Label::Key("cables.detail.levels"), Act::CableLevels)
                    .check(on(o.levels))
                    .enabled(o.sends),
            );
            e.push(
                Entry::act(Label::Key("cables.detail.master"), Act::CableMaster)
                    .check(on(o.master))
                    .enabled(o.outputs),
            );
            e.push(
                Entry::act(Label::Key("cables.detail.hover"), Act::CableHover).check(on(o.hover)),
            );
            e.push(Entry::band("cables.menu.quick"));
            let now = o.preset();
            for pr in CablePreset::ALL {
                e.push(
                    Entry::act(Label::Key(pr.key()), Act::CablePreset(pr))
                        .check(radio(now == Some(pr))),
                );
            }
        }
        Sub::Width => {
            // r51:auto — docked under the arrangement, *Auto* before the three.
            let docked = v.desk.docked;
            let now = if docked {
                prefs.docked
            } else {
                Some(prefs.width)
            };
            if docked {
                e.push(
                    Entry::act(Label::Key("kit.mixer.width.auto"), Act::WidthAuto)
                        .check(radio(now.is_none())),
                );
            }
            for mode in WidthMode::ALL {
                e.push(
                    Entry::act(Label::Key(mode.key()), Act::Width(mode))
                        .check(radio(now == Some(mode))),
                );
            }
        }
        Sub::Rows => {
            for r in Row::TOGGLES {
                e.push(
                    Entry::act(Label::Key(r.legend_key()), Act::Row(r))
                        .check(on(prefs.rows.has(r))),
                );
            }
        }
        Sub::Colourful => {
            for c in Colourful::ALL {
                e.push(
                    Entry::act(Label::Key(c.key()), Act::Colourful(c))
                        .check(radio(prefs.colourful == c)),
                );
            }
        }
        // r37:drums — the strip's own pan law, the project's first.
        Sub::StripLaw(id) => {
            let own = p.strip(id).and_then(|s| s.pan_law);
            e.push(
                Entry::act(Label::Key("padout.law.follow"), Act::StripLaw(id, None))
                    .check(radio(own.is_none())),
            );
            for law in PanLaw::ALL {
                e.push(
                    Entry::act(Label::Key(law.label_key()), Act::StripLaw(id, Some(law)))
                        .check(radio(own == Some(law))),
                );
            }
        }
        Sub::PanLaw => {
            for law in PanLaw::ALL {
                e.push(
                    Entry::act(Label::Key(law.label_key()), Act::PanLaw(law))
                        .check(radio(p.pan_law == law)),
                );
            }
        }
        // r46:input-well - *Add inputs…* (ADR 0176 §6): the grouped inputs as ticks.
        Sub::AddInputs => {
            use crate::views::input_well::{self as well, AddRow};
            let device = well::device_name(app);
            for r in well::add_rows(app, app.input_channels(), &device) {
                match r {
                    AddRow::Band(b) => e.push(Entry {
                        kind: Kind::Band,
                        then: Then::Nothing,
                        ..Entry::act(Label::Own(b), Act::AddStrip)
                    }),
                    AddRow::Separator => e.push(Entry::separator()),
                    AddRow::NoDevice => e.push(
                        Entry::act(Label::Key("rec.no_device"), Act::AddInputs).enabled(false),
                    ),
                    AddRow::Tick {
                        input,
                        label,
                        taken,
                    } => {
                        let mut en = Entry::act(
                            Label::Own(label),
                            Act::TickInput(input.first, input.stereo),
                        )
                        .check(on(well::ticked(&input)))
                        .shortcut(taken.clone().unwrap_or_default());
                        en.taken = taken.is_some();
                        e.push(en);
                    }
                    AddRow::Add(n) => e.push(
                        Entry::act(
                            Label::Own(crate::i18n::tf("input_well.add_n", &[("n", &n)])),
                            Act::AddInputs,
                        )
                        .enabled(n > 0),
                    ),
                }
            }
        }
        // r46:input-well - the one grouped menu (ADR 0176 §2), as the panel and the
        // inspector show it.
        Sub::Input(id) => {
            use crate::views::input_well::{self as well, Choice, Row};
            let device = well::device_name(app);
            for r in well::rows(app, id, app.input_channels(), &device) {
                match r {
                    Row::Band(b) => e.push(Entry {
                        kind: Kind::Band,
                        then: Then::Nothing,
                        ..Entry::act(Label::Own(b), Act::AddStrip)
                    }),
                    Row::Separator => e.push(Entry::separator()),
                    Row::NoDevice => e.push(
                        Entry::act(Label::Key("rec.no_device"), Act::InputRouting(id))
                            .enabled(false),
                    ),
                    Row::Pick {
                        choice,
                        label,
                        taken,
                        current,
                    } => {
                        let mark = if current { radio(true) } else { Check::Off };
                        let (act, check) = match choice {
                            Choice::Input(i) => (Act::Input(id, Some((i.first, i.stereo))), mark),
                            Choice::None => (Act::Input(id, None), mark),
                            Choice::Routing => (Act::InputRouting(id), Check::None),
                        };
                        let mut en = Entry::act(Label::Own(label), act)
                            .check(check)
                            .shortcut(taken.clone().unwrap_or_default());
                        en.taken = taken.is_some();
                        e.push(en);
                    }
                }
            }
        }
        // r47:inserts — the panel foot's and the inspector's list (ADR 0181 §7): the
        // master, the strips, then the interface's outputs by pair and by channel, the
        // current one ticked, the taken ones dimmed with the strip that takes them.
        Sub::Output(id) => {
            use crate::views::strip_outs::{self as outs, Row, Target};
            if p.strip(id).is_none() {
                return;
            }
            e.push(Entry::band("mixer.menu.output"));
            for r in outs::rows(app, id, app.engine.output_channel_count()) {
                match r {
                    Row::Band(b) => e.push(Entry {
                        kind: Kind::Band,
                        then: Then::Nothing,
                        ..Entry::act(Label::Own(b), Act::AddStrip)
                    }),
                    Row::Pick {
                        target,
                        label,
                        taken,
                        current,
                    } => {
                        let act = match target {
                            Target::Master => Act::Output(id, None),
                            Target::Strip(o) => Act::Output(id, Some(o)),
                            Target::Device(d) => Act::DeviceOut(id, d),
                        };
                        let label = match target {
                            Target::Master => Label::Key("mixer.master"),
                            Target::Strip(o) => match p.strip_index(o) {
                                Some(i) => Label::Own(strip_label(v, app, i)),
                                None => Label::Own(label),
                            },
                            Target::Device(_) => Label::Own(label),
                        };
                        let mut en = Entry::act(label, act)
                            .check(radio(current))
                            .shortcut(taken.clone().unwrap_or_default());
                        en.taken = taken.is_some();
                        e.push(en);
                    }
                }
            }
        }
        Sub::SendTo(id) => {
            let Some(s) = p.strip(id) else {
                return;
            };
            // Round 25 (design §4.3): a return made on the spot, the send into it with
            // it — first, so it is in reach without scrolling on a long desk.
            e.push(Entry::band("routing.menu.new_return"));
            for (key, kind) in [
                ("routing.menu.return_empty", ReturnKind::Empty),
                ("routing.menu.return_reverb", ReturnKind::Reverb),
                ("routing.menu.return_delay", ReturnKind::Delay),
            ] {
                e.push(Entry::act(Label::Key(key), Act::NewReturn(id, kind)));
            }
            e.push(Entry::band("mixer.menu.send_to"));
            for (i, other) in p.strips.iter().enumerate() {
                if other.id == id {
                    continue;
                }
                let sends = s.send_to(other.id).is_some();
                let loops = !sends && p.routing_would_cycle(id, Some(other.id));
                e.push(
                    Entry::act(
                        Label::Own(strip_label(v, app, i)),
                        Act::ToggleSend(id, other.id),
                    )
                    .check(on(sends))
                    .enabled(!loops),
                );
            }
        }
        Sub::Duck(id) => {
            e.push(Entry::band("comp.duck.hint"));
            for (i, other) in p.strips.iter().enumerate() {
                if other.id == id || p.routing_would_cycle(other.id, Some(id)) {
                    continue;
                }
                e.push(Entry::act(
                    Label::Own(strip_label(v, app, i)),
                    Act::Duck(id, other.id),
                ));
            }
        }
        Sub::Dock(id) => {
            let dock = p.strip(id).map(|s| s.dock);
            for d in Dock::ALL {
                e.push(
                    Entry::act(Label::Key(d.label_key()), Act::Dock(id, d))
                        .check(radio(dock == Some(d))),
                );
            }
        }
        Sub::Group(id) => {
            let current = p.strip(id).and_then(|s| s.group);
            e.push(Entry::act(
                Label::Key("mixer.menu.group_new"),
                Act::GroupNew(id),
            ));
            if !p.strip_groups.is_empty() {
                e.push(Entry::separator());
            }
            for g in &p.strip_groups {
                e.push(
                    Entry::act(Label::Own(g.name.clone()), Act::GroupJoin(id, g.id))
                        .check(radio(current == Some(g.id))),
                );
            }
            if current.is_some() {
                e.push(Entry::separator());
                e.push(Entry::act(
                    Label::Key("mixer.menu.group_leave"),
                    Act::GroupLeave(id),
                ));
            }
        }
        Sub::AddEffect(id) => {
            let full = p.effects_of(id).is_none_or(|s| s.len() >= MAX_INSERTS);
            // Round 43, `polish`: the chain copied, and pasted on every selected strip.
            let any = p.effects_of(id).is_some_and(|s| !s.is_empty());
            e.push(
                Entry::act(Label::Key("inserts.menu.copy_chain"), Act::CopyChain(id)).enabled(any),
            );
            e.push(
                Entry::act(Label::Key("inserts.menu.paste"), Act::PasteInserts(id))
                    .enabled(app.inserts_copied() > 0),
            );
            e.push(Entry::separator());
            if id == StripId::MASTER {
                e.push(Entry::act(
                    Label::Key("listen.panel.open"),
                    Act::MasteringAssistant,
                )); // r34:listen
            } // r34:listen
            e.push(
                Entry::act(
                    Label::Key("swap.menu.browse_effects"),
                    Act::BrowseEffects(id),
                )
                .enabled(!full),
            );
            // r39:ux-b — the effects inserted last, first (ADR 0110).
            let recent =
                crate::quick_devices::recent_seen(app, crate::picker_catalog::Role::Effect);
            if !recent.is_empty() {
                e.push(Entry::band("ux.paths.recent_effects"));
                for (i, q) in recent.iter().enumerate() {
                    e.push(
                        Entry::act(
                            Label::Own(crate::i18n::tf(
                                "ux.paths.insert_effect",
                                &[("name", &q.name)],
                            )),
                            Act::InsertRecent(id, i as u8),
                        )
                        .enabled(!full),
                    );
                }
            }
            e.push(Entry::band("effect.add"));
            for kind in EffectKind::ALL.into_iter().filter(|k| k.offered()) {
                // r37:library — the older Reverb is not offered
                e.push(
                    Entry::act(Label::Key(kind.name_key()), Act::AddEffect(id, kind))
                        .enabled(!full),
                );
            }
        }
    }
}

/// What a list reported this frame.
struct Shown {
    rect: Rect,
    clicked: Option<usize>,
    toggled: Option<usize>,
    hovered: Option<usize>,
    /// Each row's rect, for anchoring a submenu.
    row_of_hovered: Option<Rect>,
}

/// How wide a list must be for its longest row.
fn width_of(ctx: &egui::Context, items: &[Item<'_>], s: &Style) -> f32 {
    let mut w: f32 = 150.0;
    for it in items {
        if let Item::Action {
            label,
            shortcut,
            submenu,
            ..
        } = it
        {
            let t = Text {
                src: *label,
                role: Role::Body,
                caps: false,
                align: egui::Align2::LEFT_CENTER,
                policy: text::Policy::default(),
                color: s.t.text,
            };
            let mut row = 22.0 + text::measure(ctx, &t, s.tk()).x + 20.0;
            if let Some(sc) = shortcut {
                row += text::measure(ctx, &Text::new(sc, Role::Body, s.t.text), s.tk()).x + 12.0;
            }
            if *submenu {
                row += 18.0;
            }
            w = w.max(row);
        } else if let Item::Band(label) = it {
            // A band's heading, in capitals, is never cut where the rows leave it room.
            let t = Text {
                src: *label,
                role: Role::Section,
                caps: true,
                align: egui::Align2::LEFT_CENTER,
                policy: text::Policy::default(),
                color: s.t.text,
            };
            // The row's inset (4 + 4) and the heading's margin (8 + 8), and a little air.
            w = w.max(text::measure(ctx, &t, s.tk()).x + 28.0);
        }
    }
    w.min(420.0)
}

/// Show `entries` as a kit menu at `at`, scrolling when taller than the window.
fn list(
    ctx: &egui::Context,
    id: Id,
    at: Pos2,
    parent: Option<Rect>,
    entries: &[Entry],
    s: &Style,
) -> Shown {
    let items: Vec<Item<'_>> = entries
        .iter()
        .map(|e| {
            let src = match &e.label {
                Label::Key(k) => Src::Key(k),
                Label::Own(s) => Src::Str(s),
            };
            match e.kind {
                Kind::Band => Item::Band(src),
                Kind::Separator => Item::Separator,
                Kind::Action => Item::Action {
                    label: src,
                    check: e.check,
                    shortcut: e.shortcut.as_deref(),
                    submenu: matches!(e.then, Then::Sub(_)),
                    enabled: e.enabled,
                },
            }
        })
        .collect();
    let width = width_of(ctx, &items, s);
    // r46:input-well - the taken inputs' rows, in the quiet ink.
    let taken: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.taken)
        .map(|(i, _)| i)
        .collect();
    // A menu that would run off the bottom of the window moves up (a context menu opens
    // where the pointer is), and scrolls only when taller than the window.
    let screen = ctx.content_rect();
    let max_h = (screen.height() - 16.0).max(120.0);
    let h = kmenu::height(&items, s.d(1.0)).min(max_h);
    let sheet = crate::kit::automate::frame();
    let edge = sheet.total_margin().sum();
    // A submenu that would run off the right goes to its parent's left, never over it
    // (round 25: over it, a click meant for the parent's row picked the submenu's).
    let x = match parent {
        Some(p) if at.x + width > screen.right() - 8.0 => p.left() + 4.0 - width,
        _ => at.x,
    };
    let at = pos2(
        x,
        at.y.min(screen.bottom() - 8.0 - h - edge.y)
            .max(screen.top() + 8.0),
    );
    let mut out = Shown {
        rect: Rect::NOTHING,
        clicked: None,
        toggled: None,
        hovered: None,
        row_of_hovered: None,
    };
    // Its size given: egui's first (sizing) pass would hold it to its default area size —
    // 400 points tall — and every row below that sat behind a scroll that does not show
    // (round 29, review 1: the strip menu ended at Mute; Freeze and Routing were below).
    // The menu's sheet: in a popup a list paints its rows only (round 39, `des-controls`),
    // and a bare area has no frame of its own to be the sheet. The area holds the sheet's
    // edge too, or the rows would sit a pixel short and show a scroll bar.
    //
    // GitHub issue #1 (beta.14 at Windows' 200 %): the scroll area's height is the list's
    // own — at most the window's — never the room the area offers. Every submenu shared
    // one area, which remembers the size it had: a submenu opened after a shorter one was
    // squeezed into a 64-pt scroll (egui's least) while it was placed by its whole height,
    // so near the window's foot it rose far above its row; in a window 852 pt tall that
    // was most of them. Each submenu is an area of its own too (`show` names it), so none
    // inherits another's size or scroll.
    let area = egui::Area::new(id)
        .order(egui::Order::Foreground)
        .fixed_pos(at)
        .default_size(vec2(width, h) + edge)
        .constrain(true)
        .show(ctx, |ui| {
            sheet.show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(h)
                    .min_scrolled_height(h)
                    .show(ui, |ui| {
                        let (resp, clicks) = kmenu::with_taken_rows(&taken, || {
                            crate::kit::widgets::menu_list(ui, &items, width)
                        }); // r46:input-well
                        out.clicked = clicks.clicked;
                        out.toggled = clicks.toggled;
                        if let Some(p) = resp.hover_pos() {
                            for i in 0..items.len() {
                                let r = kmenu::row(resp.rect, &items, s.d(1.0), i);
                                if r.contains(p) && items[i].is_action() {
                                    out.hovered = Some(i);
                                    out.row_of_hovered = Some(r);
                                }
                            }
                        }
                    });
            });
        });
    out.rect = area.response.rect;
    out
}

/// The colour swatches of a strip or a group, in a small floating grid.
fn swatches(
    v: &MixerView,
    app: &CantusApp,
    ctx: &egui::Context,
    id: Id,
    at: Pos2,
    of: ColorOf,
    s: &Style,
) -> (Rect, Option<Act>) {
    let t = &s.t;
    let current = match of {
        ColorOf::Strip(sid) => app.project().strip(sid).and_then(|s| s.color),
        ColorOf::Group(g) => app.project().strip_group(g).map(|g| g.color),
    };
    let follow = matches!(of, ColorOf::Strip(_)) && current.is_some();
    let _ = v;
    let mut act = None;
    let cols = 4;
    let cell = 22.0;
    // r51:theme — the theme's own eight first, then the palette's.
    let colours = app.colour_swatches().concat();
    let rows = colours.len().div_ceil(cols);
    let extra = if follow { kmenu::ROW + 4.0 } else { 0.0 };
    let size = vec2(cols as f32 * cell + 12.0, rows as f32 * cell + 12.0 + extra);
    let area = egui::Area::new(id)
        .order(egui::Order::Foreground)
        .fixed_pos(at)
        .constrain(true)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let items: [Item<'_>; 0] = [];
            let _ = items;
            crate::kit::with_brush(ui.painter(), |b| {
                kmenu::paint(b, rect, s, &[], None);
            });
            for (i, c) in colours.iter().enumerate() {
                let r = Rect::from_min_size(
                    pos2(
                        rect.left() + 6.0 + (i % cols) as f32 * cell,
                        rect.top() + 6.0 + (i / cols) as f32 * cell,
                    ),
                    vec2(cell - 4.0, cell - 4.0),
                );
                let resp = ui.interact(r, id.with(i), Sense::click());
                let fill = safe_track(crate::theme::track_color(*c), t.dark, FillSize::Small);
                crate::kit::with_brush(ui.painter(), |b| {
                    b.rrect(r, s.r(3.0), Fill::Solid(fill));
                    if resp.hovered() || current == Some(*c) {
                        b.rrect_stroke(r.shrink(b.px()), s.r(3.0), 1.5, t.menu_text);
                    }
                });
                if resp.clicked() {
                    act = Some(Act::Color(of, Some(*c)));
                }
            }
            if follow {
                let r = Rect::from_min_size(
                    pos2(rect.left() + 4.0, rect.bottom() - 6.0 - kmenu::ROW),
                    vec2(rect.width() - 8.0, kmenu::ROW),
                );
                let resp = ui.interact(r, id.with("follow"), Sense::click());
                crate::kit::with_brush(ui.painter(), |b| {
                    if resp.hovered() {
                        b.rrect(r, s.s(2.0), Fill::Solid(t.menu_hover));
                    }
                    let ink = if resp.hovered() {
                        t.menu_text_hover
                    } else {
                        t.menu_text
                    };
                    let tt = Text::key("mixer.menu.color_track", Role::Body, ink)
                        .align(egui::Align2::LEFT_CENTER)
                        .policy(text::Policy::Elide(text::Elide::End));
                    let _ = text::paint(b, r.shrink2(vec2(8.0, 0.0)), &tt, s.tk());
                });
                if resp.clicked() {
                    act = Some(Act::Color(of, None));
                }
            }
        });
    (area.response.rect, act)
}

/// Show the open menu and its submenu, act on a choice, close on a click elsewhere or
/// Escape.
pub(super) fn show(v: &mut MixerView, app: &mut CantusApp, ui: &mut egui::Ui) {
    let Some((menu, at)) = v.popups.open else {
        return;
    };
    let ctx = ui.ctx().clone();
    let s = Style::current();
    let base = Id::new(("mixer-menu", v.popups.serial));
    let rows = entries(v, app, menu);
    let top = list(&ctx, base, at, None, &rows, &s);
    let mut act: Option<Act> = None;
    let mut keep_open = false;
    if let Some(i) = top.clicked.or(top.toggled) {
        match rows[i].then {
            Then::Act(a) => {
                act = Some(a);
                keep_open = top.toggled.is_some() || a.keeps_open();
            }
            Then::Sub(sub) => {
                let r = top.row_of_hovered.unwrap_or(top.rect);
                v.popups.sub = Some((sub, pos2(top.rect.right() - 4.0, r.top() - 4.0), i));
            }
            Then::Nothing => {}
        }
    }
    // A submenu opens on hover, and stays while the pointer is on it or on its row.
    if let (Some(i), Some(r)) = (top.hovered, top.row_of_hovered) {
        if let Then::Sub(sub) = rows[i].then {
            if v.popups.sub.is_none_or(|(s0, _, _)| s0 != sub) {
                v.popups.sub = Some((sub, pos2(top.rect.right() - 4.0, r.top() - 4.0), i));
            }
        } else {
            v.popups.sub = None;
        }
    }
    let mut sub_rect = Rect::NOTHING;
    if let Some((sub, sat, row)) = v.popups.sub {
        // One area per submenu (GitHub issue #1): see `list`.
        let sid = base.with(("sub", row));
        match sub {
            Sub::Colors(of) => {
                let (r, a) = swatches(v, app, &ctx, sid, sat, of, &s);
                sub_rect = r;
                act = act.or(a);
            }
            _ => {
                let mut sub_rows = Vec::new();
                sub_entries(v, app, sub, &mut sub_rows);
                let shown = list(&ctx, sid, sat, Some(top.rect), &sub_rows, &s);
                sub_rect = shown.rect;
                if let Some(i) = shown.clicked.or(shown.toggled) {
                    if let Then::Act(a) = sub_rows[i].then {
                        act = Some(a);
                        keep_open = shown.toggled.is_some() || a.keeps_open();
                    }
                }
            }
        }
    }
    let fresh = std::mem::take(&mut v.popups.fresh);
    // Round 25: rows that open another menu where this one was.
    match act {
        Some(Act::RouteMenu(id)) => {
            v.popups.open(Menu::Route(id), at);
            return;
        }
        Some(Act::OpenRoute(r)) => {
            v.popups.close();
            crate::views::route_menu::open(&ctx, super::route_owner(), r, at);
            return;
        }
        _ => {}
    }
    if let Some(a) = act {
        apply(v, app, a);
        if !keep_open {
            v.popups.close();
        }
        return;
    }
    // r39:ux-b — Esc closes it when it is what opened last (ADR 0110, `crate::esc`).
    let layer = crate::esc::Layer::Other(egui::Id::new("cantus-mixer-menu-esc"));
    crate::esc::open(&ctx, layer);
    let escape = crate::esc::take(&ctx, layer);
    let (pressed, pointer) = ctx.input(|i| (i.pointer.any_pressed(), i.pointer.interact_pos()));
    let inside = pointer.is_some_and(|p| {
        top.rect.contains(p)
            || sub_rect.contains(p)
            || v.popups.anchor.is_some_and(|a| a.contains(p))
    });
    if escape || (pressed && !inside && !fresh) {
        v.popups.close();
    }
}

/// Do what a row says.
fn apply(v: &mut MixerView, app: &mut CantusApp, act: Act) {
    let mut prefs = v.prefs.current;
    match act {
        // r39:ux-b — the effects of the strip's menu (ADR 0110).
        Act::InsertRecent(id, i) => {
            let recent = crate::quick_devices::recent(app, crate::picker_catalog::Role::Effect);
            if let Some(q) = recent.get(i as usize) {
                let purpose = crate::picker::PickPurpose::AddEffect { strip: id };
                crate::quick_devices::add(app, &q.key, purpose);
            }
        }
        Act::Mix(a) => snap_menu::apply(v, app, a), // r36:mix
        Act::Freeze(id) => match app.freeze_holding_strip(id) {
            Some(h) => app.unfreeze_target(h),
            None => app.freeze_target(cantus_core::FreezeTarget::Strip(id)),
        },
        Act::Bounce(id) => app.bounce_strip(id),
        Act::SplitKit(t) => {
            app.split_kit(t); // r37:drums
        }
        Act::MergeKit(t) => {
            app.merge_kit(t); // r37:drums
        }
        Act::StripLaw(id, law) => {
            app.exec(Command::SetStripPanLaw { id, law }); // r37:drums
        }
        Act::Rename(id) => {
            if let Some(s) = app.project().strip(id) {
                let name = s.name.clone();
                v.rename = Some((super::Renaming::Strip(id), name));
            }
        }
        Act::RenameGroup(g) => v.begin_group_rename(app, g),
        Act::Color(ColorOf::Strip(id), color) => {
            app.exec(Command::SetStripColor { id, color });
        }
        Act::Color(ColorOf::Group(id), color) => {
            if let Some(color) = color {
                app.exec(Command::SetStripGroupColor { id, color });
            }
        }
        Act::Solo(id) => app.toggle_strip_solo(id),
        Act::Mute(id) => app.toggle_strip_mute(id),
        Act::Monitor(id, mode) => super::monitor::set(app, id, mode), // r50:desk
        Act::Mono(id) => {
            if let Some(w) = app.project().strip(id).map(|s| s.width) {
                app.exec(Command::SetStripWidth {
                    id,
                    width: if w <= 0.005 { 1.0 } else { 0.0 },
                });
            }
        }
        Act::RouteHere(id) => {
            let others: Vec<StripId> = app
                .strip_selection()
                .into_iter()
                .filter(|s| *s != id)
                .collect();
            app.route_strips_to(&others, Some(id));
        }
        Act::SendHere(id) => {
            let others: Vec<StripId> = app
                .strip_selection()
                .into_iter()
                .filter(|s| *s != id)
                .collect();
            app.send_strips_to(&others, id);
        }
        Act::KeyHere(id) => {
            app.key_selection_into(id); // r45:looks
        }
        Act::KeyThere(id) => {
            app.key_into_selection(id); // r45:looks
        }
        Act::Submix(id) => {
            let members = targets(app, id);
            app.route_to_new_bus(&members, &[]);
        }
        Act::RouteTrack(track, id) => app.route_track(track, Some(id)),
        Act::Duck(strip, key) => {
            if let Some(effect) = app.duck_strip_from(strip, key) {
                app.open_effect_editor(strip, effect);
            }
        }
        Act::Dock(id, d) => {
            let targets = targets(app, id);
            app.set_strips_dock(&targets, d);
        }
        Act::GroupNew(id) => {
            let targets = targets(app, id);
            app.create_strip_group(&targets);
        }
        Act::GroupJoin(id, g) => {
            let targets = targets(app, id);
            app.add_strips_to_group(&targets, g);
        }
        Act::GroupLeave(id) => {
            let targets = targets(app, id);
            app.remove_strips_from_group(&targets);
        }
        Act::Move(id, d) => app.move_strip(id, d),
        Act::Attach(id, t) => {
            app.attach_strip(id, t);
        }
        Act::Remove(id) => app.remove_strip(id),
        Act::GroupSelect(g) => {
            let members: Vec<StripId> = app.project().strips_in_group(g).map(|s| s.id).collect();
            if let Some(first) = members.first().copied() {
                app.select_strip(first);
                app.selected_strips = members;
            }
        }
        Act::GroupDissolve(g) => app.dissolve_strip_group(g),
        // r47:inserts — through the one rule (ADR 0181 §7): leaving a device output for the
        // master or a strip, or the other way, is one undo step.
        Act::Output(id, output) => {
            use crate::views::strip_outs::{command, Target};
            let to = output.map_or(Target::Master, Target::Strip);
            if let Some(c) = command(app.project(), id, to) {
                app.exec(c);
            }
        }
        Act::DeviceOut(id, d) => {
            use crate::views::strip_outs::{command, Target};
            if let Some(c) = command(app.project(), id, Target::Device(d)) {
                app.exec(c);
            }
        }
        Act::ToggleSend(id, to) => {
            if app
                .project()
                .strip(id)
                .and_then(|s| s.send_to(to))
                .is_some()
            {
                app.remove_strip_send(id, to);
            } else {
                app.set_strip_send(id, Send::new(to));
                app.end_gesture();
            }
        }
        Act::SendOnOff(id, to) => {
            if let Some(send) = app.project().strip(id).and_then(|s| s.send_to(to)).copied() {
                app.set_strip_send(
                    id,
                    Send {
                        enabled: !send.enabled,
                        ..send
                    },
                );
                app.end_gesture();
            }
        }
        Act::Width(mode) => {
            if v.desk.docked {
                prefs.docked = Some(mode);
            } else {
                prefs.width = mode;
            }
            v.prefs.set(prefs);
        }
        Act::WidthAuto => {
            prefs.docked = None;
            v.prefs.set(prefs);
        }
        Act::Row(r) => {
            prefs.rows.toggle(r);
            v.prefs.set(prefs);
        }
        Act::Colourful(c) => {
            prefs.colourful = c;
            v.prefs.set(prefs);
        }
        Act::InsertsPanel => {
            prefs.inserts = !prefs.inserts;
            v.prefs.set(prefs);
        }
        Act::Learn(id, what) => {
            if let Some(t) = crate::controllers::strip_learn_target(id, what) {
                app.learn_target(t);
            }
        }
        Act::LearnSlot(fx, what) => {
            app.learn_target(crate::controllers::slot_learn_target(fx, what));
        }
        // One undo step, one status for the whole strip or insert (review 1, #51).
        Act::ForgetStrip(id) => {
            let all: Vec<_> = (0..8)
                .filter_map(|w| crate::controllers::strip_learn_target(id, w))
                .collect();
            let name = crate::automation::target_parts(
                app.project(),
                &cantus_core::AutoTarget::StripGain(id),
            )
            .0;
            app.forget_targets(&all, &name);
        }
        // The status names the insert, not one of its controls (review 2, #46).
        Act::ForgetSlot(fx) => app.forget_slot(fx),
        Act::MasterAutoMode(mode) => {
            app.exec(Command::SetMasterAutoMode { mode });
        }
        Act::Automate(id, what) => app.automate(strip_target(id, what)),
        Act::Modulate(id, what) => {
            // Beside the pointer, where the menu was.
            app.modulators.popup = Some((strip_target(id, what), egui::Rect::NOTHING));
        }
        Act::ResetRatio => {
            prefs.ratio = super::layout::DEFAULT_RATIO;
            v.prefs.set(prefs);
        }
        Act::Wave => app.run_action(Action::ToggleMeterWave),
        Act::PanLaw(law) => {
            if app.project().pan_law != law {
                // r34:stems — the stems' strips trimmed with it, one undo step.
                app.exec(crate::stems_ui::pan_law_command(app.project(), law));
            }
        }
        Act::UnmuteAll => app.unmute_all_strips(),
        Act::SoloOff => app.clear_strip_solos(),
        Act::AddStrip => app.add_strip(),
        Act::AddEffect(id, kind) => app.add_effect(id, kind),
        Act::BrowseEffects(strip) => {
            app.open_picker(crate::picker::PickPurpose::AddEffect { strip });
        }
        Act::SwapEffect(strip, effect) => {
            app.open_picker(crate::picker::PickPurpose::ReplaceEffect { strip, effect });
        }
        Act::OpenEffect(id, fx) => app.open_effect_editor(id, fx),
        Act::Hosting(fx, a) => crate::views::plugin_notice::run_menu(
            app,
            crate::views::plugin_notice::Target::Insert(fx),
            a,
        ),
        Act::HostedView(fx, a) => {
            crate::hosted_view::run(app, crate::views::plugin_notice::Target::Insert(fx), a)
        }
        Act::Bypass(strip, effect, bypass) => {
            app.exec(Command::SetEffectBypass {
                strip,
                effect,
                bypass,
            });
        }
        Act::MoveEffect(strip, effect, index) => {
            app.exec(Command::MoveEffect {
                strip,
                effect,
                index,
            });
        }
        Act::RemoveEffect(id, fx) => app.remove_effect(id, fx),
        Act::CopyInsert(id, fx) => app.copy_insert(id, fx),
        Act::DuplicateInsert(id, fx) => app.duplicate_insert(id, fx),
        Act::CopyChain(id) => app.copy_chain(id),
        Act::PasteInserts(id) => {
            app.paste_inserts(id);
        }
        Act::MasteringAssistant => crate::ai_tools::listen::panel::open(app), // r34:listen
        Act::MasterFx(enabled) => {
            app.exec(Command::SetMasterFxEnabled { enabled });
        }
        Act::FxOn(id, enabled) => {
            app.exec(Command::SetStripFxEnabled { id, enabled });
        }
        Act::Reveal(i) => {
            if let Some(take) = app.mix_recorder.takes.get(i) {
                reveal(&take.path);
            }
        }
        Act::StopTake => app.stop_capture(),
        // r46:input-well - through the input row's rule (ADR 0176): an empty strip's
        // input makes its audio track.
        Act::Input(id, input) => {
            let choice = match input {
                Some((first, true)) => {
                    crate::views::input_well::Choice::Input(cantus_core::TrackInput::stereo(first))
                }
                Some((first, false)) => {
                    crate::views::input_well::Choice::Input(cantus_core::TrackInput::mono(first))
                }
                None => crate::views::input_well::Choice::None,
            };
            crate::views::input_well::apply(app, id, &choice);
        }
        Act::TickInput(first, stereo) => {
            let input = if stereo {
                cantus_core::TrackInput::stereo(first)
            } else {
                cantus_core::TrackInput::mono(first)
            };
            crate::views::input_well::toggle_tick(&input);
        }
        Act::AddInputs => {
            let picks = crate::views::input_well::take_ticks();
            if let Some(cmd) = crate::views::input_well::add_inputs_command(app, &picks) {
                app.exec(cmd);
            }
        }
        Act::InputRouting(id) => {
            crate::views::input_well::apply(app, id, &crate::views::input_well::Choice::Routing)
        }
        Act::Arm(id) => arm_strip(app, id),
        Act::Capture(id) => app.toggle_capture(cantus_engine::CaptureTarget::Strip(id)),
        Act::NewReturn(id, kind) => {
            let sources = targets(app, id);
            app.new_return(&sources, kind);
        }
        // Opened by `show`, where the menu's place is known.
        Act::RouteMenu(_) | Act::OpenRoute(_) => {}
        Act::CableScope(sc) => {
            prefs.cable_opts.scope = sc;
            v.prefs.set(prefs);
        }
        Act::CableKind(k) => {
            prefs.cable_opts.toggle(k);
            v.prefs.set(prefs);
        }
        Act::CableLevels => {
            prefs.cable_opts.levels = !prefs.cable_opts.levels;
            v.prefs.set(prefs);
        }
        Act::CableMaster => {
            prefs.cable_opts.master = !prefs.cable_opts.master;
            v.prefs.set(prefs);
        }
        Act::CableHover => {
            prefs.cable_opts.hover = !prefs.cable_opts.hover;
            v.prefs.set(prefs);
        }
        Act::CableStyle(st) => {
            app.settings.cable_style = st;
            app.store_settings();
        }
        Act::CableShowAll => {
            prefs.cables = if prefs.cables == CableView::All {
                CableView::Selected
            } else {
                CableView::All
            };
            v.prefs.set(prefs);
        }
        Act::CablePreset(pr) => {
            prefs.cable_opts = pr.opts();
            // "Only the selection's …" means the selection's alone: the band shows them.
            if pr != CablePreset::Everything {
                prefs.cables = CableView::Selected;
            }
            v.prefs.set(prefs);
        }
    }
}

/// The strip menu's *Its routes* rows (round 25): its output to a strip, each send and
/// each key into one of its inserts — a click opens that route's own menu.
fn route_entries(app: &CantusApp, id: StripId, e: &mut Vec<Entry>) {
    let p = app.project();
    let Some(s) = p.strip(id) else {
        return;
    };
    let name = |x: StripId| crate::views::route_menu::strip_label(app, x);
    let mut rows: Vec<Entry> = Vec::new();
    if let Some(out) = s.output {
        rows.push(Entry::act(
            Label::Own(crate::i18n::tf(
                "routing.menu.row_output",
                &[("to", &name(out))],
            )),
            Act::OpenRoute(Route::output(id, out)),
        ));
    }
    for send in &s.sends {
        let mut level = level_text(send.level);
        if send.tap != SendTap::Post {
            level.push(' ');
            level.push_str(&crate::i18n::t(send.tap.label_key()));
        }
        rows.push(
            Entry::act(
                Label::Own(crate::i18n::tf(
                    "routing.menu.row_send",
                    &[("to", &name(send.to))],
                )),
                Act::OpenRoute(Route::send(id, send.to)),
            )
            .shortcut(level)
            .check(on(send.enabled)),
        );
    }
    for fx in &s.effects {
        if let Some(from) = fx.sidechain {
            rows.push(Entry::act(
                Label::Own(crate::i18n::tf(
                    "routing.menu.row_key",
                    &[
                        ("from", &name(from)),
                        ("effect", &crate::i18n::t(fx.spec.kind.name_key())),
                    ],
                )),
                Act::OpenRoute(Route {
                    from,
                    to: id,
                    kind: RouteKind::Key(Some(fx.id)),
                }),
            ));
        }
    }
    // r41:key-wiring — the instruments playing into it keyed from another strip (ADR 0154).
    for t in p.tracks.iter().filter(|t| t.strip == Some(id)) {
        if let Some(from) = t.key() {
            rows.push(Entry::act(
                Label::Own(crate::i18n::tf(
                    "routing.menu.row_key",
                    &[
                        ("from", &name(from)),
                        (
                            "effect",
                            &crate::views::route_menu::track_input_label(app, t.id),
                        ),
                    ],
                )),
                Act::OpenRoute(Route::track_key(p, from, t.id)),
            ));
        }
    }
    if !rows.is_empty() {
        e.push(Entry::band("routing.menu.routes"));
        e.extend(rows);
    }
}

// r46:input-well - the track a strip records is `views::input_well::rec_track`.

/// Whether any track on the strip has an input, and whether all of those are armed.
/// Allocates nothing (the desk asks every frame).
pub(super) fn rec_state(app: &CantusApp, id: StripId) -> (bool, bool) {
    let mut any = false;
    let mut all = true;
    for t in app
        .project()
        .tracks_on_strip(id)
        .filter(|t| t.input.is_some())
    {
        any = true;
        all &= t.armed;
    }
    (any, any && all)
}

/// Arm the strip's input tracks, or disarm them when all are armed: one undo step.
pub(super) fn arm_strip(app: &mut CantusApp, id: StripId) {
    let (any, all) = rec_state(app, id);
    if !any {
        return;
    }
    let commands: Vec<Command> = app
        .project()
        .tracks_on_strip(id)
        .filter(|t| t.input.is_some() && t.armed == all)
        .map(|t| Command::SetTrackArmed {
            id: t.id,
            armed: !all,
        })
        .collect();
    if !commands.is_empty() {
        app.exec(Command::Batch {
            label_key: "cmd.set_track_armed".into(),
            commands,
        });
    }
}

/// Show a file in the system's file browser.
fn reveal(path: &std::path::Path) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open")
        .arg("-R")
        .arg(path)
        .spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    if let Some(dir) = path.parent() {
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    }
}

/// The strip's (or the master's) volume (0), pan (1) or width (2) as a target.
fn strip_target(id: StripId, what: u8) -> cantus_core::AutoTarget {
    use cantus_core::AutoTarget as A;
    match (id.is_master(), what) {
        (true, 0) => A::MasterGain,
        (true, 1) => A::MasterPan,
        (true, _) => A::MasterWidth,
        (false, 0) => A::StripGain(id),
        (false, 1) => A::StripPan(id),
        (false, _) => A::StripWidth(id),
    }
}

/// A strip's (or the master's) MIDI learn rows (round 29, ADR 0062): its volume, pan,
/// width, mute and solo (the master has no mute or solo), each checked when mapped, and
/// *Forget* when anything is.
fn learn_entries(app: &CantusApp, id: StripId, e: &mut Vec<Entry>) {
    e.push(Entry::band("ctl.menu.band"));
    let mut mapped = false;
    for (what, key) in [
        (0u8, "ctl.menu.volume"),
        (1, "ctl.menu.pan"),
        (2, "ctl.menu.width"),
        (3, "ctl.menu.mute"),
        (4, "ctl.menu.solo"),
        (5, "ctl.menu.fx"),
        (6, "ctl.menu.arm"),
        (7, "strip_monitor.learn_menu"), // r50:desk
    ] {
        let Some(t) = crate::controllers::strip_learn_target(id, what) else {
            continue;
        };
        // The record arm and Monitor: a strip with tracks that record into it.
        if matches!(what, 6 | 7) && !rec_state(app, id).0 {
            continue;
        }
        let m = app.is_mapped(&t);
        mapped |= m;
        e.push(Entry::act(Label::Key(key), Act::Learn(id, what)).check(on(m)));
    }
    if mapped {
        e.push(Entry::act(
            Label::Key("ctl.menu.forget"),
            Act::ForgetStrip(id),
        ));
    }
}

/// r50:desk — No, Auto and Yes, each with what it means at the right; the one the strip has
/// checked, none when its tracks differ.
fn monitor_entries(app: &CantusApp, id: StripId, e: &mut Vec<Entry>) {
    use super::monitor::{self, Heard};
    let now = monitor::of(app.project(), id);
    for m in monitor::MODES {
        e.push(
            Entry::act(
                Label::Key(crate::record_session::monitor_key(m)),
                Act::Monitor(id, m),
            )
            .check(on(now == Some(Heard::All(m))))
            .shortcut(crate::i18n::t(monitor::means(m))),
        );
    }
}

/// A strip's (or the master's) automation rows: its volume, pan and width (ADR 0027) —
/// and their modulation (ADR 0057).
fn automate_entries(id: StripId, e: &mut Vec<Entry>) {
    e.push(Entry::band("auto.menu.band"));
    e.push(Entry::act(
        Label::Key("auto.track.volume"),
        Act::Automate(id, 0),
    ));
    e.push(Entry::act(
        Label::Key("auto.track.pan"),
        Act::Automate(id, 1),
    ));
    e.push(Entry::act(
        Label::Key("auto.strip.width"),
        Act::Automate(id, 2),
    ));
    e.push(Entry::band("mods.menu.band"));
    for (what, key) in [
        (0, "mods.menu.volume"),
        (1, "mods.menu.pan"),
        (2, "mods.menu.width"),
    ] {
        e.push(Entry::act(Label::Key(key), Act::Modulate(id, what)));
    }
}

// r37:drums — the strip menu's *Split to strips* / *Merge back* and its pan law, driven as
// a click drives them (the review of round 37's first delivery, item 7).
#[cfg(test)]
#[path = "mixer_menu_outs_tests.rs"] // r47:inserts
mod outs_tests;

#[cfg(test)]
mod padout_menu_tests {
    use super::*;
    use cantus_core::{InstrumentSpec, Project, PulsusParams};

    fn app() -> (CantusApp, cantus_core::TrackId, StripId) {
        let mut p = Project::new("Kit");
        let mut t = p.make_track("Drums");
        t.instrument = InstrumentSpec::Pulsus(PulsusParams::studio());
        let (id, s) = (t.id, t.strip.unwrap());
        p.tracks.push(t);
        let app = CantusApp::from_parts(Some(p), cantus_engine::EngineHandle::dummy(), false);
        (app, id, s)
    }

    /// The action of the entry labelled `key` in strip `s`'s menu, and whether it is enabled.
    fn find(v: &MixerView, app: &CantusApp, s: StripId, key: &str) -> Option<(Act, bool)> {
        entries(v, app, Menu::Strip(s))
            .into_iter()
            .find_map(|e| match (e.label, e.then) {
                (Label::Key(k), Then::Act(a)) if k == key => Some((a, e.enabled)),
                _ => None,
            })
    }

    #[test]
    fn the_strip_menu_splits_and_merges_the_kit() {
        let (mut app, t, kit) = app();
        let mut v = MixerView::default();
        let (split, on) = find(&v, &app, kit, "padout.menu.split").expect("the entry");
        assert!(on);
        let (_, merge_on) = find(&v, &app, kit, "padout.menu.merge").unwrap();
        assert!(!merge_on, "nothing to merge yet");
        apply(&mut v, &mut app, split);
        assert!(cantus_core::padout::is_split(app.project(), t));
        // From a pad's strip too.
        let pad = app.project().tracks[0].instrument.output_strips()[0];
        let (merge, on) = find(&v, &app, pad, "padout.menu.merge").expect("on a pad strip");
        assert!(on);
        apply(&mut v, &mut app, merge);
        assert!(!cantus_core::padout::is_split(app.project(), t));
    }

    #[test]
    fn the_strip_menu_sets_a_strips_own_pan_law() {
        let (mut app, _, kit) = app();
        let mut v = MixerView::default();
        apply(&mut v, &mut app, Act::StripLaw(kit, Some(PanLaw::ZeroDb)));
        assert_eq!(
            app.project().strip(kit).unwrap().pan_law,
            Some(PanLaw::ZeroDb)
        );
        let labels: Vec<&str> = entries(&v, &app, Menu::Strip(kit))
            .iter()
            .filter_map(|e| match e.label {
                Label::Key(k) => Some(k),
                _ => None,
            })
            .collect();
        assert!(
            labels.contains(&"padout.law.own"),
            "the menu says the strip has its own law"
        );
        apply(&mut v, &mut app, Act::StripLaw(kit, None));
        assert_eq!(app.project().strip(kit).unwrap().pan_law, None);
    }
}
