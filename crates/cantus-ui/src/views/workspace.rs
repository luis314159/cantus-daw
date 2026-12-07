//! The workspace (ADR 0024 §5): the window's areas as tabs that dock, split, stack and
//! float — arrangement, piano roll, channel rack, mixer, inspector and every device
//! editor — hosted by `egui_dock` and skinned with the kit.
//!
//! - **The default layout**: the arrangement in the centre, the lower zone holding the
//!   mixer, the piano roll and the channel rack as tabs, the inspector on the right.
//! - **Show and hide**: F5 arrangement, F6 rack, F7 piano roll, F9 mixer (FL's keys) and I
//!   the inspector toggle their area ([`Workspace::toggle`]); the toolbar has a key for
//!   each, and the status bar's corners hold the lower zone's and the inspector's.
//! - **Every splitter**: drag to resize (a 1-px line lights on hover, with a grip);
//!   **right-click resets** it; **double-click toggles** between its last two positions.
//!   The inspector keeps its width in points when the window is resized.
//! - **Floating windows snap** to each other and to the workspace's edges within 8 pt while
//!   dragged; **Alt** disables snapping (FL). F12 closes the floating device windows.
//! - **Device windows dock by default and float by choice** ([`super::workspace_device`]).
//! - The tree is serialised with the named layouts (`crate::layout`); a layout from before
//!   the dock is migrated to it.
//!
//! The dock is taken out of the application for the frame (`std::mem::take`), so each tab
//! can call its view with `&mut CantusApp`, exactly as the views were called before.

use super::workspace_device::{self as device, DeviceKey};
use crate::app::CentralView;
use crate::kit::glyph::Glyph;
use egui::{Context, Id, Pos2, Rect, Vec2};
use egui_dock::{DockState, Node, NodeIndex, NodePath, SurfaceIndex, TabIndex, TabPath};
use serde::{Deserialize, Serialize};

/// The inspector's width by default, in points (ADR 0024 §7).
pub const INSPECTOR_W: f32 = 280.0;
/// The sample browser's width when it opens, in points.
pub const BROWSER_W: f32 = 260.0;
/// The share of the height the arrangement takes above the lower zone by default.
pub const ARRANGEMENT_SHARE: f32 = 0.46;
/// How close a floating window's edge must come to another edge to snap to it, in points.
pub const SNAP: f32 = 8.0;

/// One area of the workspace: what a tab shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Pane {
    Arrangement,
    PianoRoll,
    ChannelRack,
    Mixer,
    Inspector,
    /// The devices panel: every instrument and effect to browse and drag (round 20,
    /// `views::picker_panel`), docked at the left like FL's browser.
    Devices,
    /// The sample browser (ADR 0030): FL's browser, at the left.
    Browser,
    /// The clip browser (round 26, ADR 0037): link groups and clips as tiles to drag onto
    /// the arrangement, FL's playlist picker panel; at the left, Alt+F5.
    Clips,
    /// The Routing tab: the routing graph as a matrix (round 25, `views::routing`), in the
    /// lower zone beside the mixer; Alt+F9.
    Routing,
    /// The controller mappings (round 29, ADR 0062, `views::controllers`): every MIDI
    /// mapping, global and the project's, in the lower zone beside the mixer; Ctrl+Shift+K.
    Controllers,
    /// The undo history (round 31, ADR 0072, `views::history`): every step, the current one
    /// marked, a click goes there; beside the inspector; Alt+H.
    History,
    /// The Score pane (round 32, ADR 0075, `views::score_view`): the selected track's part
    /// engraved, beside the piano roll in the lower zone; *View ▸ Score*.
    Score,
    /// The Session pane (round 33, ADR 0077, `views::session`): the clip launcher, a tab
    /// beside the arrangement — Tab brings one or the other to the front.
    Session,
    /// The Stage (round 35, ADR 0091, `crate::stage::dock`): the docked dancers. // r35:stage
    Stage, // r35:stage
    /// The Grooves panel (round 46, ADR 0178, `views::grooves`): the drum groove library
    /// and the user's saved grooves, at the left like the browser. // r46:grooves
    Grooves, // r46:grooves
    /// A device editor, by the key its window registered under. Never saved: devices
    /// are opened by the project, not by the layout.
    Device(DeviceKey),
}

impl Pane {
    /// The areas a layout is made of, in the toolbar's order.
    pub const ZONES: [Pane; 5] = [
        Pane::Arrangement,
        Pane::ChannelRack,
        Pane::PianoRoll,
        Pane::Mixer,
        Pane::Inspector,
    ];

    /// The i18n key of its name.
    pub fn title_key(self) -> &'static str {
        match self {
            Pane::Arrangement => "workspace.pane.arrangement",
            Pane::PianoRoll => "workspace.pane.piano_roll",
            Pane::ChannelRack => "workspace.pane.channel_rack",
            Pane::Mixer => "workspace.pane.mixer",
            Pane::Inspector => "workspace.pane.inspector",
            Pane::Devices => "picker.panel.title",
            Pane::Browser => "samples.title",
            Pane::Clips => "links.browser.title",
            Pane::Routing => "matrix.pane",
            Pane::Controllers => "ctl.pane",
            Pane::History => "workflow.history.pane",
            Pane::Score => "score.pane",
            Pane::Session => "session.pane",
            Pane::Stage => "stage.pane",      // r35:stage
            Pane::Grooves => "grooves.title", // r46:grooves
            Pane::Device(_) => "workspace.pane.device",
        }
    }

    /// The i18n key of what its toolbar key does.
    pub fn toggle_key(self) -> &'static str {
        match self {
            Pane::Arrangement => "workspace.toggle.arrangement",
            Pane::PianoRoll => "workspace.toggle.piano_roll",
            Pane::ChannelRack => "workspace.toggle.channel_rack",
            Pane::Mixer => "workspace.toggle.mixer",
            Pane::Inspector => "workspace.toggle.inspector",
            Pane::Devices => "picker.menu.view_devices",
            Pane::Browser => "samples.toggle",
            Pane::Clips => "links.browser.toggle",
            Pane::Routing => "matrix.toggle",
            Pane::Controllers => "ctl.toggle",
            Pane::History => "action.view-history",
            Pane::Score => "action.view-score",
            Pane::Session => "action.toggle-session-view",
            Pane::Stage => "stage.toggle",     // r35:stage
            Pane::Grooves => "grooves.toggle", // r46:grooves
            Pane::Device(_) => "workspace.pane.device",
        }
    }

    pub fn glyph(self) -> Glyph {
        match self {
            Pane::Arrangement => Glyph::Arrangement,
            Pane::PianoRoll => Glyph::PianoRoll,
            Pane::ChannelRack => Glyph::Rack,
            Pane::Mixer => Glyph::Mixer,
            Pane::Inspector => Glyph::Inspector,
            Pane::Devices => Glyph::Browser,
            Pane::Browser => Glyph::Browser,
            Pane::Clips => Glyph::Link,
            Pane::Routing => Glyph::Send,
            Pane::Controllers => Glyph::Controller,
            Pane::History => Glyph::Undo,
            Pane::Score => Glyph::Score,
            Pane::Session => Glyph::Session,
            Pane::Stage => Glyph::Stage,  // r35:stage
            Pane::Grooves => Glyph::Rack, // r46:grooves
            Pane::Device(_) => Glyph::Device,
        }
    }

    /// Whether it belongs in the lower zone: the three editors that used to take turns in
    /// the centre of the window, and the Routing tab beside the mixer.
    pub fn is_lower(self) -> bool {
        matches!(
            self,
            Pane::PianoRoll
                | Pane::ChannelRack
                | Pane::Mixer
                | Pane::Routing
                | Pane::Controllers
                | Pane::Score
        )
    }

    /// The legacy central view this pane is, if it is one.
    pub fn central(self) -> Option<CentralView> {
        match self {
            Pane::PianoRoll => Some(CentralView::PianoRoll),
            Pane::ChannelRack => Some(CentralView::ChannelRack),
            Pane::Mixer => Some(CentralView::Mixer),
            _ => None,
        }
    }

    pub fn of_central(c: CentralView) -> Pane {
        match c {
            CentralView::PianoRoll => Pane::PianoRoll,
            CentralView::ChannelRack => Pane::ChannelRack,
            CentralView::Mixer => Pane::Mixer,
        }
    }
}

/// The dock a fresh install opens with, and what *Reset layout* returns to: the
/// arrangement in the centre, the lower zone (mixer, piano roll, rack) under it, the
/// inspector on the right.
pub fn default_dock() -> DockState<Pane> {
    let mut d = DockState::new(vec![Pane::Arrangement]);
    let s = d.main_surface_mut();
    let [centre, _] = s.split_right(NodeIndex::root(), 0.78, vec![Pane::Inspector]);
    s.split_below(
        centre,
        ARRANGEMENT_SHARE,
        vec![Pane::Mixer, Pane::PianoRoll, Pane::ChannelRack],
    );
    d
}

/// Per splitter: the other of its last two positions, and where a drag started.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub(super) struct SplitMemo {
    pub(super) surface: usize,
    pub(super) node: usize,
    pub(super) other: Option<f32>,
    pub(super) drag_from: Option<f32>,
}

/// A tab's right-click menu, while open.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct TabMenu {
    pub pane: Pane,
    pub at: Pos2,
    /// The frame it opened in: the click that opened it is no click outside it (round 39:
    /// it closed in the frame it opened, so a tab's menu never showed).
    pub fresh: bool,
}

/// The workspace: the dock and what the splitters, the snapping and the toggles remember.
pub struct Workspace {
    pub dock: DockState<Pane>,
    pub(super) splits: Vec<SplitMemo>,
    /// The split fractions at the start of the frame, per (surface, node).
    pub(super) fractions: Vec<(usize, usize, f32)>,
    /// The floating window being snapped while it is dragged.
    pub(super) snapping: Option<SurfaceIndex>,
    /// The dock's area last frame.
    pub(super) area: Rect,
    /// Sizes a layout imposes on the next frame: inspector width, arrangement height.
    pub(super) pending: Option<(f32, f32)>,
    /// The inspector's width in points, kept when the window is resized.
    pub(super) inspector_w: f32,
    /// A width was just imposed: measure it next frame and correct what the dock's own
    /// margins took (a split sets a fraction, not points).
    pub(super) check_inspector: bool,
    /// Whether the inspector was collapsed to its rail last frame.
    pub(super) inspector_collapsed: bool,
    /// What the lower-zone toggle hid, to bring it back as it was.
    lower_hidden: Vec<Pane>,
    lower_active: Option<Pane>,
    /// The central view the application asked for last (`app.central`).
    pub(super) synced_central: Option<CentralView>,
    /// Scratch, reused every frame.
    pub(super) active: Vec<Pane>,
    pub(super) focused: Option<Pane>,
    pub(super) bars: Vec<Rect>,
    /// Per bar: where its last tab ends this frame (round 39: the mixer's header takes the
    /// room right of them).
    pub(super) tab_ends: Vec<f32>,
    pub(super) wanted: Vec<DeviceKey>,
    pub(super) menu: Option<TabMenu>,
    pub(super) titles: super::workspace_skin::Titles,
    /// Areas collapsed to their tab bar (round 39, ADR 0110, `workspace_fold`).
    pub(super) folds: Vec<super::workspace_fold::Fold>,
    /// The area maximised and the main surface it took (round 39, ADR 0110).
    pub(super) maximised: Option<super::workspace_fold::Maximised>,
    /// What a maximised area leaves beside it (round 40, `look`): the app's setting,
    /// handed in at start and on every change.
    pub(super) maximise_keeps: super::owner_look::MaximiseKeeps,
    /// Several screens (ADR 0148): the areas another window's dock holds (a device editor
    /// opened is never given a tab here when another window has it), whether this dock
    /// takes the device editors opened now (the window the user is working in), and where a
    /// tab can be moved to — set by the application before the dock is drawn.
    pub(crate) elsewhere: Vec<Pane>,
    pub(crate) adds_devices: bool,
    pub(crate) move_targets: Vec<(String, crate::windows::Target)>,
    /// The tab being dragged, as of the last pass.
    pub(crate) tab_drag: Option<Pane>,
    /// Round 42 (ADR 0161): what each device tab covered when it came to the front of its
    /// leaf — the tab that was showing there before. A device tab that leaves its leaf
    /// while it is still in front (closed, floated) gives the front back to it.
    pub(crate) covered: Vec<(DeviceKey, Pane)>,
    /// The tab in front of each leaf at the end of the last frame: how a device tab that
    /// came forward by any road (placed, its tab clicked, dragged in) learns what it covered.
    pub(super) fronts: Vec<Pane>,
}

impl Default for Workspace {
    /// The default dock, with the inspector at its width in points on the first frame.
    fn default() -> Self {
        let mut ws = Workspace::with_dock(default_dock());
        ws.impose_sizes(INSPECTOR_W, 0.0);
        ws
    }
}

impl Workspace {
    pub fn with_dock(dock: DockState<Pane>) -> Workspace {
        Workspace {
            dock,
            splits: Vec::new(),
            fractions: Vec::new(),
            snapping: None,
            area: Rect::NOTHING,
            pending: None,
            inspector_w: INSPECTOR_W,
            check_inspector: false,
            inspector_collapsed: false,
            lower_hidden: Vec::new(),
            lower_active: None,
            synced_central: None,
            active: Vec::with_capacity(16),
            focused: None,
            bars: Vec::with_capacity(8),
            tab_ends: Vec::with_capacity(8),
            wanted: Vec::with_capacity(4),
            menu: None,
            titles: Default::default(),
            folds: Vec::new(),
            maximised: None,
            maximise_keeps: Default::default(),
            elsewhere: Vec::new(),
            adds_devices: true,
            move_targets: Vec::new(),
            tab_drag: None,
            covered: Vec::with_capacity(4),
            fronts: Vec::with_capacity(8),
        }
    }

    /// Take a layout's shape: its dock (migrated if it is from before the dock) and, on the
    /// next frame, its sizes.
    pub fn load(&mut self, layout: &crate::layout::Layout) {
        // Device editors stay where they are: a layout does not open or close them.
        let devices: Vec<Pane> = self
            .dock
            .iter_all_tabs()
            .map(|(_, p)| *p)
            .filter(|p| matches!(p, Pane::Device(_)))
            .collect();
        self.maximised = None;
        self.dock = layout.dock_state();
        self.set_folds(&layout.folds);
        for d in devices {
            self.place(d);
        }
        self.impose_sizes(layout.inspector, layout.arrangement);
        self.splits.clear();
        self.synced_central = None;
        self.menu = None;
    }

    /// The area the keys act in (the focused leaf's tab in front), if any.
    pub fn focused_pane(&self) -> Option<Pane> {
        self.focused
    }

    /// Whether a tab's menu is open (its rows ask where the tab can go).
    pub fn menu_open(&self) -> bool {
        self.menu.is_some()
    }

    /// Every area in this dock (several screens, ADR 0148).
    pub fn panes(&self) -> Vec<Pane> {
        self.dock.iter_all_tabs().map(|(_, p)| *p).collect()
    }

    /// Whether the dock holds nothing at all.
    pub fn is_empty(&self) -> bool {
        self.dock.iter_all_tabs().next().is_none()
    }

    /// Where `pane` is, if it is in the dock.
    pub fn find(&self, pane: Pane) -> Option<TabPath> {
        self.dock.find_tab(&pane)
    }

    /// Whether `pane` is in the dock at all (it may be behind another tab).
    pub fn contains(&self, pane: Pane) -> bool {
        self.find(pane).is_some()
    }

    /// Whether `pane` is on screen: in the dock and the active tab of its leaf.
    pub fn is_visible(&self, pane: Pane) -> bool {
        self.find(pane).is_some_and(|p| {
            self.dock
                .leaf(p.node_path())
                .is_ok_and(|leaf| leaf.active == p.tab)
        })
    }

    /// F5 / F6 / F7 / F9 / I: hide an area that is showing; bring one that is behind
    /// another tab to the front; put one that is not there back where it belongs.
    pub fn toggle(&mut self, pane: Pane) {
        // Showing or hiding an area while one is maximised gives the others back first
        // (round 39, ADR 0110): its own key un-maximises it, another's brings that one up.
        if let Some(m) = self.maximised() {
            // r40:look — the inspector kept beside a maximised area hides alone.
            if pane == Pane::Inspector && self.drop_kept_inspector() {
                return;
            }
            self.restore_maximised();
            if m != pane {
                self.reveal(pane);
            }
            return;
        }
        if self.is_visible(pane) {
            self.hide(pane);
        } else {
            self.reveal(pane);
        }
    }

    /// Take `pane` out of the dock. A device's tab gives its leaf back to what it covered
    /// (round 42, ADR 0161, [`Self::device_leaves`]).
    pub fn hide(&mut self, pane: Pane) {
        if self.maximised.is_some() && !matches!(pane, Pane::Device(_)) {
            self.restore_maximised();
        }
        if let Some(path) = self.find(pane) {
            if let Pane::Device(key) = pane {
                self.device_leaves(key, path, |dock| {
                    dock.remove_tab(path);
                });
                self.forget_covered(key);
            } else {
                self.dock.remove_tab(path);
            }
        }
    }

    /// Float a docked device's tab in a window of its own at `rect` (round 42): what it
    /// covered in its leaf comes back in front, as when it closes.
    pub(crate) fn detach_device(
        &mut self,
        key: DeviceKey,
        path: TabPath,
        rect: Rect,
    ) -> SurfaceIndex {
        let mut surface = SurfaceIndex::main();
        self.device_leaves(key, path, |dock| surface = dock.detach_tab(path, rect));
        surface
    }

    /// **The view comes back** (round 42, ADR 0161): run `take` — which takes the device
    /// `key`'s tab at `path` out of its leaf — and, when that tab was the one in front of
    /// its leaf, bring forward the tab it covered when it came there, if that tab is still
    /// in the same leaf. A device tab that was behind another (the user brought the mixer or
    /// the arrangement forward while it was open) changes nothing: closing it never pulls
    /// the user back to a view they left. Keys that acted in the device's leaf act in the
    /// tab brought back.
    pub(crate) fn device_leaves(
        &mut self,
        key: DeviceKey,
        path: TabPath,
        take: impl FnOnce(&mut DockState<Pane>),
    ) {
        let leaf = self
            .dock
            .leaf(path.node_path())
            .ok()
            .map(|l| (l.active == path.tab, l.tabs.len()));
        let was_front = leaf.is_some_and(|(front, _)| front);
        let focused_here = self.dock.focused_leaf() == Some(path.node_path());
        take(&mut self.dock);
        if !was_front || leaf.is_some_and(|(_, n)| n < 2) {
            return;
        }
        let Some(back) = self.covered_by(key) else {
            return;
        };
        if let Some(at) = self
            .find(back)
            .filter(|p| p.node_path() == path.node_path())
        {
            let _ = self.dock.set_active_tab(at);
            if focused_here {
                self.dock.set_focused_node_and_surface(at.node_path());
            }
        }
    }

    /// What device `key` covered, following devices since closed down to a tab that is
    /// still in the dock (a device opened over another that has gone gives the front to what
    /// that one covered).
    fn covered_by(&self, key: DeviceKey) -> Option<Pane> {
        let mut at = key;
        for _ in 0..8 {
            let p = self.covered.iter().find(|c| c.0 == at).map(|c| c.1)?;
            match p {
                Pane::Device(k) if !self.contains(p) => at = k,
                _ => return Some(p),
            }
        }
        None
    }

    /// Record that device `key` came to the front of a leaf over `pane`.
    pub(crate) fn note_covered(&mut self, key: DeviceKey, pane: Pane) {
        if pane == Pane::Device(key) {
            return;
        }
        match self.covered.iter_mut().find(|c| c.0 == key) {
            Some(c) => c.1 = pane,
            None => self.covered.push((key, pane)),
        }
    }

    /// A device left the dock for good: devices that covered it now cover what it covered.
    fn forget_covered(&mut self, key: DeviceKey) {
        let under = self.covered.iter().find(|c| c.0 == key).map(|c| c.1);
        self.covered.retain(|c| c.0 != key);
        if let Some(u) = under {
            for c in &mut self.covered {
                if c.1 == Pane::Device(key) {
                    c.1 = u;
                }
            }
        }
    }

    /// End of a frame: every leaf whose front is a device that was not in front last frame
    /// learns what it covered — the tab of that leaf that was in front last frame.
    pub(super) fn watch_fronts(&mut self) {
        // A frame allocates nothing here: a few leaves, kept in fixed room.
        let mut found = [(0u64, Pane::Arrangement); 8];
        let mut n = 0;
        for (_, leaf) in self.dock.iter_leaves() {
            let Some(front) = leaf.tabs.get(leaf.active.0).copied() else {
                continue;
            };
            if let Pane::Device(key) = front {
                if !self.fronts.contains(&front) && n < found.len() {
                    if let Some(was) = leaf
                        .tabs
                        .iter()
                        .copied()
                        .find(|t| *t != front && self.fronts.contains(t))
                    {
                        found[n] = (key, was);
                        n += 1;
                    }
                }
            }
        }
        for &(k, p) in &found[..n] {
            self.note_covered(k, p);
        }
        let Workspace { dock, fronts, .. } = self;
        fronts.clear();
        fronts.extend(
            dock.iter_leaves()
                .filter_map(|(_, l)| l.tabs.get(l.active.0).copied()),
        );
    }

    /// Make `pane` the tab showing in its leaf, putting it back in the dock if it is not
    /// there.
    pub fn reveal(&mut self, pane: Pane) {
        match self.find(pane) {
            Some(path) => {
                let _ = self.dock.set_active_tab(path);
                self.dock.set_focused_node_and_surface(path.node_path());
            }
            None => {
                if self.maximised.is_some() && !matches!(pane, Pane::Device(_)) {
                    self.restore_maximised();
                    if self.contains(pane) {
                        return self.reveal(pane);
                    }
                }
                self.place(pane)
            }
        }
    }

    /// The first leaf on the main surface holding a tab that satisfies `f`.
    fn main_leaf(&self, f: impl Fn(Pane) -> bool) -> Option<NodeIndex> {
        self.dock
            .main_surface()
            .iter()
            .enumerate()
            .find(|(_, n)| n.iter_tabs().any(|t| f(*t)))
            .map(|(i, _)| NodeIndex(i))
    }

    /// Put `pane` back where it belongs.
    fn place(&mut self, pane: Pane) {
        let width = if self.area.is_positive() {
            self.area.width()
        } else {
            1280.0
        };
        let inspector_share = (1.0 - self.inspector_w / width).clamp(0.5, 0.95);
        let lower = self.main_leaf(Pane::is_lower);
        let arrangement = self.main_leaf(|p| p == Pane::Arrangement);
        let inspector = self.main_leaf(|p| p == Pane::Inspector);
        let browser = self.main_leaf(|p| p == Pane::Browser); // r46:grooves
        let s = self.dock.main_surface_mut();
        if s.is_empty() {
            *s = egui_dock::Tree::new(vec![pane]);
            return;
        }
        let append = |s: &mut egui_dock::Tree<Pane>, node: NodeIndex, pane: Pane| {
            if let Node::Leaf(leaf) = &mut s[node] {
                leaf.tabs.push(pane);
                leaf.active = TabIndex(leaf.tabs.len() - 1);
            }
            s.set_focused_node(node);
        };
        match pane {
            p if p.is_lower() => match (lower, arrangement) {
                (Some(node), _) => append(s, node, p),
                (None, Some(node)) => {
                    s.split_below(node, ARRANGEMENT_SHARE, vec![p]);
                }
                (None, None) => match inspector {
                    Some(node) => {
                        s.split_left(node, inspector_share, vec![p]);
                    }
                    None => s.push_to_first_leaf(p),
                },
            },
            Pane::Arrangement => match (lower, inspector) {
                (Some(node), _) => {
                    s.split_above(node, ARRANGEMENT_SHARE, vec![Pane::Arrangement]);
                }
                (None, Some(node)) => {
                    s.split_left(node, inspector_share, vec![Pane::Arrangement]);
                }
                (None, None) => s.push_to_first_leaf(Pane::Arrangement),
            },
            Pane::Inspector => {
                s.split_right(NodeIndex::root(), inspector_share, vec![Pane::Inspector]);
            }
            // A tab beside the inspector (round 31), else at the right as the inspector is.
            Pane::History => match inspector {
                Some(node) => append(s, node, Pane::History),
                None => {
                    s.split_right(NodeIndex::root(), inspector_share, vec![Pane::History]);
                }
            },
            // At the left edge, a browser's width (FL's, Ableton's).
            Pane::Devices => {
                // `split_left` gives the new (left) node `fraction` of the width.
                let share = (260.0 / width).clamp(0.12, 0.3);
                s.split_left(NodeIndex::root(), share, vec![Pane::Devices]);
            }
            Pane::Browser => {
                // At the left of everything, as wide as FL's browser. `split_left` gives
                // the new (left) node `fraction` of the width (egui_dock's SplitNode keeps
                // the left child's share, whatever its docs say).
                let share = (BROWSER_W / width).clamp(0.12, 0.3);
                s.split_left(NodeIndex::root(), share, vec![Pane::Browser]);
            }
            // r46:grooves — at the left edge too, a little wider than the browser: its rows
            // carry a thumbnail.
            // r46:grooves — at the left of the column the arrangement and the lower zone share
            // (full height; the inspector keeps its width), else at the left of everything.
            Pane::Grooves => {
                let w = super::grooves::WIDTH;
                match arrangement.map(|n| n.parent().unwrap_or(n)) {
                    // A tab beside the sound browser when it is open (its «Grooves» tab
                    // opens it there).
                    _ if browser.is_some() => append(s, browser.expect("checked"), Pane::Grooves),
                    Some(node) => {
                        let share = (w / (width * inspector_share)).clamp(0.2, 0.34);
                        s.split_left(node, share, vec![Pane::Grooves]);
                    }
                    None => {
                        let share = (w / width).clamp(0.14, 0.32);
                        s.split_left(NodeIndex::root(), share, vec![Pane::Grooves]);
                    }
                }
            }
            // Beside the arrangement, where FL keeps the playlist's picker panel: at the left
            // of the arrangement's area when it is open (its share of that area), else at the
            // left of everything.
            Pane::Clips => {
                let w = super::clip_browser::WIDTH;
                match arrangement {
                    Some(node) => {
                        // A fifth of the arrangement's area: about FL's picker panel beside a
                        // playlist, whatever the window measured when the pane was placed.
                        let share = (w / (width * inspector_share)).clamp(0.2, 0.3);
                        s.split_left(node, share, vec![Pane::Clips]);
                    }
                    None => {
                        let share = (w / width).clamp(0.1, 0.3);
                        s.split_left(NodeIndex::root(), share, vec![Pane::Clips]);
                    }
                }
            }
            Pane::Stage => crate::stage::dock::place(s, inspector, inspector_share), // r35:stage
            // Round 42 (ADR 0161): what it covers is remembered, so it comes back in front
            // when the device's tab leaves.
            Pane::Device(key) => match arrangement.or(lower) {
                Some(node) => {
                    let under = match &s[node] {
                        Node::Leaf(leaf) => leaf.tabs.get(leaf.active.0).copied(),
                        _ => None,
                    };
                    append(s, node, pane);
                    if let Some(u) = under {
                        self.note_covered(key, u);
                    }
                }
                None => s.push_to_first_leaf(pane),
            },
            // A tab just before the arrangement's, as Live's two views share the centre: a
            // tab closed after them (a device's) leaves the arrangement in front.
            Pane::Session => match (arrangement, lower, inspector) {
                (Some(node), _, _) => {
                    if let Node::Leaf(leaf) = &mut s[node] {
                        let at = leaf
                            .tabs
                            .iter()
                            .position(|t| *t == Pane::Arrangement)
                            .unwrap_or(0);
                        leaf.tabs.insert(at, Pane::Session);
                        leaf.active = TabIndex(at);
                    }
                    s.set_focused_node(node);
                }
                (None, Some(node), _) => {
                    s.split_above(node, ARRANGEMENT_SHARE, vec![Pane::Session]);
                }
                (None, None, Some(node)) => {
                    s.split_left(node, inspector_share, vec![Pane::Session]);
                }
                (None, None, None) => s.push_to_first_leaf(Pane::Session),
            },
            _ => s.push_to_first_leaf(pane),
        }
    }

    /// The status bar's lower-zone toggle: hide the whole lower zone, or bring back what it
    /// held.
    pub fn toggle_lower(&mut self) {
        let showing: Vec<Pane> = self
            .dock
            .iter_all_tabs()
            .map(|(_, p)| *p)
            .filter(|p| p.is_lower())
            .collect();
        if showing.is_empty() {
            let panes = if self.lower_hidden.is_empty() {
                vec![Pane::Mixer, Pane::PianoRoll, Pane::ChannelRack]
            } else {
                std::mem::take(&mut self.lower_hidden)
            };
            for p in panes {
                if !self.elsewhere.contains(&p) {
                    self.place(p);
                }
            }
            if let Some(a) = self.lower_active.take() {
                self.reveal(a);
            }
        } else {
            self.lower_active = showing.iter().copied().find(|p| self.is_visible(*p));
            for p in &showing {
                self.hide(*p);
            }
            self.lower_hidden = showing;
        }
    }

    /// Whether any lower-zone editor is in the dock.
    pub fn lower_shown(&self) -> bool {
        self.dock.iter_all_tabs().any(|(_, p)| p.is_lower())
    }

    /// F12: close every floating device window — but the pinned ones (round 42, ADR 0161:
    /// a pinned editor stays until it is closed by its own ✕).
    pub fn close_floating_devices(&mut self, ctx: &Context) {
        // One at a time: taking a tab out can move the others' nodes.
        loop {
            let next = self
                .dock
                .iter_all_tabs()
                .filter(|(path, _)| !path.surface.is_main())
                .find_map(|(_, p)| match p {
                    Pane::Device(k) if !device::is_pinned(ctx, *k) => Some(*k),
                    _ => None,
                });
            let Some(key) = next else {
                break;
            };
            device::mark_closed(ctx, key);
            self.hide(Pane::Device(key));
        }
    }

    /// Esc over a floating device window closes it. Returns whether one was closed.
    pub fn close_hovered_floating_device(&mut self, ctx: &Context) -> bool {
        let Some(pos) = ctx.pointer_hover_pos() else {
            return false;
        };
        // A pinned window is closed by Esc only when it is the one clicked last (round 42,
        // ADR 0161): the pointer resting over it is not aiming at it.
        let hit = self
            .dock
            .iter_all_tabs()
            .filter(|(path, _)| !path.surface.is_main())
            .find_map(|(path, p)| match p {
                Pane::Device(k) if !device::is_pinned(ctx, *k) => {
                    let leaf = self.dock.leaf(path.node_path()).ok()?;
                    leaf.rect.contains(pos).then_some(*k)
                }
                _ => None,
            });
        match hit {
            Some(key) => {
                device::mark_closed(ctx, key);
                self.hide(Pane::Device(key));
                true
            }
            None => false,
        }
    }

    /// Float a docked pane as a window, or dock a floating one back where it belongs.
    pub fn toggle_float(&mut self, pane: Pane) {
        let Some(path) = self.find(pane) else {
            return;
        };
        if path.surface.is_main() {
            let size = self
                .dock
                .leaf(path.node_path())
                .map(|l| l.rect.size())
                .ok()
                .filter(|s| s.x > 1.0 && s.y > 1.0)
                .unwrap_or(Vec2::new(640.0, 420.0));
            let at = self.area.center() - size * 0.5;
            let at = if self.area.is_positive() {
                at
            } else {
                Pos2::new(120.0, 120.0)
            };
            match pane {
                Pane::Device(key) => {
                    self.detach_device(key, path, Rect::from_min_size(at, size));
                }
                _ => {
                    self.dock.detach_tab(path, Rect::from_min_size(at, size));
                }
            }
        } else {
            self.dock.remove_tab(path);
            self.place(pane);
        }
    }

    /// Whether `pane` floats in a window of its own.
    pub fn is_floating(&self, pane: Pane) -> bool {
        self.find(pane).is_some_and(|p| !p.surface.is_main())
    }

    /// Impose a layout's sizes on the next frame: the inspector's width and the
    /// arrangement's height, in points.
    pub fn impose_sizes(&mut self, inspector: f32, arrangement: f32) {
        self.pending = Some((inspector, arrangement));
        if inspector > 0.0 {
            self.inspector_w = inspector;
        }
    }

    /// The inspector's width and the arrangement's height as laid out last frame, if they
    /// are showing.
    pub fn measured_sizes(&self) -> (Option<f32>, Option<f32>) {
        let size = |pane: Pane| {
            self.find(pane)
                .filter(|p| p.surface.is_main())
                .and_then(|p| self.dock.leaf(p.node_path()).ok())
                .map(|l| l.rect.size())
                .filter(|s| s.x.is_finite() && s.x > 0.0 && s.y.is_finite() && s.y > 0.0)
        };
        (
            size(Pane::Inspector).map(|s| s.x),
            size(Pane::Arrangement).map(|s| s.y),
        )
    }

    pub(super) fn memo(&mut self, path: NodePath) -> &mut SplitMemo {
        let (surface, node) = (path.surface.0, path.node.0);
        match self
            .splits
            .iter()
            .position(|m| m.surface == surface && m.node == node)
        {
            Some(i) => &mut self.splits[i],
            None => {
                self.splits.push(SplitMemo {
                    surface,
                    node,
                    ..Default::default()
                });
                self.splits.last_mut().expect("just pushed")
            }
        }
    }
}

// The frame: before the dock, the dock, after it.
pub use super::workspace_frame::show;

/// A tab's id in egui: stable across frames and layouts.
pub(crate) fn pane_id(p: Pane) -> Id {
    Id::new(("cantus-pane", p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_dock_holds_every_area_with_the_mixer_in_front() {
        let ws = Workspace::default();
        for p in Pane::ZONES {
            assert!(ws.contains(p), "{p:?} is in the default dock");
        }
        assert!(ws.is_visible(Pane::Arrangement));
        assert!(ws.is_visible(Pane::Mixer));
        assert!(ws.is_visible(Pane::Inspector));
        assert!(!ws.is_visible(Pane::PianoRoll), "behind the mixer's tab");
    }

    #[test]
    fn a_key_hides_what_shows_fronts_what_hides_and_restores_what_is_gone() {
        let mut ws = Workspace::default();
        // Behind a tab: brought to the front, not hidden.
        ws.toggle(Pane::PianoRoll);
        assert!(ws.is_visible(Pane::PianoRoll));
        assert!(!ws.is_visible(Pane::Mixer));
        // Showing: hidden.
        ws.toggle(Pane::PianoRoll);
        assert!(!ws.contains(Pane::PianoRoll));
        // Gone: back into the lower zone, beside the others, in front.
        ws.toggle(Pane::PianoRoll);
        assert!(ws.is_visible(Pane::PianoRoll));
        let lower = ws.find(Pane::Mixer).unwrap().node_path();
        assert_eq!(ws.find(Pane::PianoRoll).unwrap().node_path(), lower);
        // The arrangement comes back above the lower zone, the inspector at the right.
        ws.hide(Pane::Arrangement);
        ws.hide(Pane::Inspector);
        ws.reveal(Pane::Arrangement);
        ws.reveal(Pane::Inspector);
        assert!(ws.is_visible(Pane::Arrangement) && ws.is_visible(Pane::Inspector));
        match ws.dock.main_surface().root_node() {
            Some(Node::Horizontal(_)) => {}
            other => panic!("the inspector splits the root at the right: {other:?}"),
        }
    }

    #[test]
    fn everything_can_go_and_come_back() {
        let mut ws = Workspace::default();
        for p in Pane::ZONES {
            ws.hide(p);
        }
        assert!(ws.dock.iter_all_tabs().next().is_none());
        ws.reveal(Pane::Mixer);
        ws.reveal(Pane::Arrangement);
        assert!(ws.is_visible(Pane::Mixer) && ws.is_visible(Pane::Arrangement));
    }

    #[test]
    fn the_lower_zone_toggle_hides_all_three_and_brings_them_back_as_they_were() {
        let mut ws = Workspace::default();
        ws.reveal(Pane::ChannelRack);
        ws.toggle_lower();
        assert!(!ws.lower_shown());
        ws.toggle_lower();
        for p in [Pane::Mixer, Pane::PianoRoll, Pane::ChannelRack] {
            assert!(ws.contains(p));
        }
        assert!(
            ws.is_visible(Pane::ChannelRack),
            "the one in front stays in front"
        );
    }

    #[test]
    fn an_area_floats_and_docks_back() {
        let mut ws = Workspace::default();
        ws.toggle_float(Pane::Mixer);
        assert!(ws.is_floating(Pane::Mixer));
        ws.toggle_float(Pane::Mixer);
        assert!(!ws.is_floating(Pane::Mixer));
        assert!(ws.is_visible(Pane::Mixer));
    }

    #[test]
    fn a_device_docks_beside_the_arrangement() {
        let mut ws = Workspace::default();
        ws.reveal(Pane::Device(7));
        let at = ws.find(Pane::Device(7)).unwrap();
        assert!(at.surface.is_main(), "docked, not floating");
        assert_eq!(
            at.node_path(),
            ws.find(Pane::Arrangement).unwrap().node_path()
        );
        assert!(ws.is_visible(Pane::Device(7)));
    }
}

#[cfg(test)]
mod device_leaves_tests {
    //! Round 42 (ADR 0161): a device tab that leaves its leaf while in front gives the front
    //! back to the tab it covered — and only then.
    use super::*;

    fn front_of(ws: &Workspace, pane: Pane) -> Pane {
        let p = ws.find(pane).unwrap();
        let leaf = ws.dock.leaf(p.node_path()).unwrap();
        leaf.tabs[leaf.active.0]
    }

    /// A workspace whose arrangement is hidden: a device opens over the lower zone.
    fn over_the_mixer() -> Workspace {
        let mut ws = Workspace::default();
        ws.hide(Pane::Arrangement);
        ws.reveal(Pane::Mixer);
        assert_eq!(front_of(&ws, Pane::Mixer), Pane::Mixer);
        ws
    }

    #[test]
    fn a_device_closed_in_front_gives_back_the_tab_it_covered() {
        let mut ws = over_the_mixer();
        ws.reveal(Pane::Device(7));
        assert_eq!(
            front_of(&ws, Pane::Mixer),
            Pane::Device(7),
            "it covers the mixer"
        );
        ws.hide(Pane::Device(7));
        // egui_dock alone would show the tab before it: the channel rack.
        assert_eq!(front_of(&ws, Pane::Mixer), Pane::Mixer);
    }

    #[test]
    fn a_device_floated_out_gives_back_the_tab_it_covered() {
        let mut ws = over_the_mixer();
        ws.reveal(Pane::Device(7));
        ws.toggle_float(Pane::Device(7));
        assert!(ws.is_floating(Pane::Device(7)));
        assert_eq!(front_of(&ws, Pane::Mixer), Pane::Mixer);
    }

    #[test]
    fn a_device_closed_behind_another_tab_changes_nothing() {
        let mut ws = over_the_mixer();
        ws.reveal(Pane::Device(7));
        // The user brings the piano roll forward while the editor is open.
        ws.reveal(Pane::PianoRoll);
        ws.hide(Pane::Device(7));
        assert_eq!(
            front_of(&ws, Pane::Mixer),
            Pane::PianoRoll,
            "never pulled back to the mixer"
        );
    }

    #[test]
    fn devices_stacked_give_the_front_back_in_turn() {
        let mut ws = over_the_mixer();
        ws.reveal(Pane::Device(7));
        ws.reveal(Pane::Device(8));
        assert_eq!(front_of(&ws, Pane::Mixer), Pane::Device(8));
        // The first closes while behind: the second now covers what the first covered.
        ws.hide(Pane::Device(7));
        assert_eq!(front_of(&ws, Pane::Mixer), Pane::Device(8));
        ws.hide(Pane::Device(8));
        assert_eq!(front_of(&ws, Pane::Mixer), Pane::Mixer);
    }

    #[test]
    fn a_device_over_the_session_leaves_the_session_in_front() {
        let mut ws = Workspace::default();
        ws.reveal(Pane::Session);
        assert_eq!(front_of(&ws, Pane::Arrangement), Pane::Session);
        ws.reveal(Pane::Device(7));
        ws.hide(Pane::Device(7));
        assert_eq!(front_of(&ws, Pane::Arrangement), Pane::Session);
    }
}

#[cfg(test)]
mod session_tests {
    use super::*;

    /// Round 33 (ADR 0077): the Session pane comes in just before the arrangement's tab, so
    /// Tab swaps the two and a device tab closed after them leaves the arrangement in front.
    #[test]
    fn the_session_comes_beside_the_arrangement_and_gives_it_back() {
        let mut ws = Workspace::default();
        assert!(!ws.contains(Pane::Session));
        ws.reveal(Pane::Session);
        assert!(ws.is_visible(Pane::Session));
        let a = ws.find(Pane::Arrangement).unwrap();
        let s = ws.find(Pane::Session).unwrap();
        assert_eq!(a.node_path(), s.node_path());
        ws.reveal(Pane::Arrangement);
        assert!(ws.is_visible(Pane::Arrangement) && !ws.is_visible(Pane::Session));
    }
}
