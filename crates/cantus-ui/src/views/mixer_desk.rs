//! What the desk shows, worked out once per project revision rather than once a frame:
//! the items of each dock in desk order, where each strip sits, what each strip is called
//! and coloured, the routes the cable band draws, each strip's chain in one line, and —
//! per selected strip — which strips it could send to without closing a loop.
//!
//! This is what makes the 64-strip desk cheap (ADR 0024 §13): the old desk walked the
//! routing graph for every strip every frame to build a menu nobody had open (O(N³),
//! 2.8 ms and 8,064 allocations at 64 strips). Here the graph is walked once when the
//! project or the selection changes, into buffers that keep their capacity; the cable
//! band reads `edges` and `place` and allocates nothing a frame (ADR 0041 §12).

use crate::app::CantusApp;
use cantus_core::routing::{self, Edge, EdgeKind};
use cantus_core::{Color, Dock, EffectSlot, GroupId, StripId};

/// What the desk draws, left to right, in one dock: strips and the separators of the
/// groups they sit in. A collapsed group is its separator alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Item {
    /// The gap before a user group's band, carrying the group (r40:tymp-ui: its band is
    /// the group's mark; this is the space before it).
    Separator(GroupId),
    /// The gap after a band, or before an instrument's family (r40:tymp-ui).
    Gap,
    /// A strip, and its index in the project's strips.
    Strip(StripId, usize),
    /// r48:desk — the unused strips at the desk's end, folded into one column: the first's
    /// project index and how many.
    Fold { first: usize, count: usize },
}

/// Where a strip's name comes from, so it is borrowed at paint time, never copied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    /// The strip's own name.
    Own,
    /// The name of the track at this index (the first one feeding the strip).
    Track(usize),
    /// Nothing: the number says it all.
    None,
}

/// What a strip shows that is derived from the rest of the project.
#[derive(Clone, Copy, Debug)]
pub struct Info {
    pub label: Label,
    /// Its own colour, else its first track's, else its group's.
    pub color: Option<Color>,
    /// It goes somewhere other than the master (an output to a strip, or a send): its
    /// port is filled.
    pub goes: bool,
    /// The icon of its first track that wears one (round 39, ADR 0113 §4): drawn on the
    /// strip's head in the track's colour.
    pub glyph: Option<crate::views::track_glyphs::TrackGlyph>,
    /// r45:looks — the icon of the first track playing into it (ADR 0177 §5): its chosen
    /// one, else its type's. Which of the two a head draws is the user's choice
    /// (Settings ▸ Appearance ▸ *Strip icons*), read where it is drawn.
    pub lead: Option<HeadIcon>,
}

/// r45:looks — the icon a strip's head shows (ADR 0177 §5).
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum HeadIcon {
    /// An icon the user chose for the track.
    Glyph(crate::views::track_glyphs::TrackGlyph),
    /// The icon the track's instrument implies, as the arrangement draws it.
    Kind(cantus_core::TrackIcon),
}

impl Info {
    /// r45:looks — the icon the strip shows under the user's choice: the first routed
    /// track's own (its chosen icon, else its type's), or only a chosen icon (round 44).
    pub fn head_icon(&self) -> Option<HeadIcon> {
        use crate::views::owner_look_more::{strip_icons, StripIcons};
        match strip_icons() {
            StripIcons::Track => self.lead,
            StripIcons::Chosen => self.glyph.map(HeadIcon::Glyph),
        }
    }
}

/// One insert as a strip lists it: the kind's short name ("Comp"), the unit's
/// ("Comprimo"), whether it plays, and whether a sidechain keys it.
#[derive(Clone, Debug, PartialEq)]
pub struct Insert {
    pub kind: String,
    pub unit: String,
    pub on: bool,
    pub keyed: bool,
    /// r48:desk — the effect's family, whose colour its lamp wears (ADR 0184, board 3).
    pub family: crate::kit::Function,
    /// The strip its key listens to (a project index).
    pub key_src: Option<usize>,
}

fn inserts_of(p: &cantus_core::Project, effects: &[EffectSlot]) -> Vec<Insert> {
    effects
        .iter()
        .map(|e| Insert {
            kind: short_name(e),
            unit: crate::history_text::effect_name(e),
            on: !e.bypass,
            keyed: e.sidechain.is_some(),
            family: crate::views::fx::frame::hue_of(e.spec.kind), // r48:desk
            key_src: e.sidechain.and_then(|k| p.strip_index(k)),
        })
        .collect()
}

/// Points an EQ thumbnail is sampled at, 20 Hz … 20 kHz.
pub const EQ_PTS: usize = 64;

/// One strip's EQ thumbnail: its response in dB and what it was made from.
#[derive(Clone, Copy, Debug)]
pub struct EqThumb {
    key: u64,
    pub db: [f32; EQ_PTS],
    /// Anything shapes the sound (a flat EQ is one quiet line).
    pub shaped: bool,
    /// Where its bands are, as a share of the thumbnail's width (20 Hz … 20 kHz, by
    /// octaves): the strip's own three when they shape it, else the first EQ insert's first
    /// three playing bands (r39:lo-mixer — Large's band dots on the real bands).
    pub dots: [Option<f32>; 3],
}

impl Default for EqThumb {
    fn default() -> Self {
        EqThumb {
            key: u64::MAX,
            db: [0.0; EQ_PTS],
            shaped: false,
            dots: [None; 3],
        }
    }
}

/// What a thumbnail is made of, as a hash: the strip's bands and every EQ insert's switch
/// and parameters.
fn eq_key(eq: Option<&cantus_core::StripEq>, effects: &[EffectSlot]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    if let Some(eq) = eq {
        for b in &eq.bands {
            (b.freq_hz.to_bits(), b.gain_db.to_bits(), b.q.to_bits()).hash(&mut h);
        }
    }
    for e in effects
        .iter()
        .filter(|e| e.spec.kind == cantus_core::EffectKind::Eq)
    {
        e.bypass.hash(&mut h);
        for (k, v) in &e.spec.params {
            (k, v.to_bits()).hash(&mut h);
        }
    }
    h.finish()
}

impl EqThumb {
    /// Bring the thumbnail up to date with `eq` and `effects`; a hash when nothing moved.
    fn update(&mut self, eq: Option<&cantus_core::StripEq>, effects: &[EffectSlot]) {
        let key = eq_key(eq, effects);
        if key == self.key {
            return;
        }
        self.key = key;
        let sr = 48_000.0;
        let mut strip = cantus_dsp::ChannelEq::default();
        let own = eq.filter(|e| !e.is_flat());
        if let Some(e) = own {
            for (i, b) in e.bands.iter().enumerate() {
                strip.set_band(i, sr, b.freq_hz, b.gain_db, b.q);
            }
        }
        let inserts: Vec<_> = effects
            .iter()
            .filter(|e| e.spec.kind == cantus_core::EffectKind::Eq && !e.bypass)
            .map(|e| cantus_engine::eq_bands(&e.spec))
            .collect();
        let at = |hz: f32| ((hz.max(20.0) / 20.0).log10() / 3.0).clamp(0.0, 1.0);
        self.dots = [None; 3];
        match own {
            Some(e) => {
                for (d, b) in self.dots.iter_mut().zip(&e.bands) {
                    *d = Some(at(b.freq_hz));
                }
            }
            None => {
                if let Some(bands) = inserts.first() {
                    for (d, b) in self.dots.iter_mut().zip(bands.iter().filter(|b| b.active)) {
                        *d = Some(at(b.freq));
                    }
                }
            }
        }
        self.shaped = false;
        for (i, d) in self.db.iter_mut().enumerate() {
            let f = i as f32 / (EQ_PTS - 1) as f32;
            let hz = 20.0 * 1000f32.powf(f);
            let mut v = 0.0;
            if own.is_some() {
                v += strip.magnitude_db(sr, hz);
            }
            for bands in &inserts {
                v += cantus_dsp::Aequalis::response_db(bands, sr, hz);
            }
            *d = v;
            self.shaped |= v.abs() > 0.05;
        }
    }
}

/// Where a strip's port is, in any width mode: its dock, and how many strips and group
/// separators come before it there. A strip folded into a collapsed group sits at its
/// separator (`folded`), where its cables gather.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub dock: Dock,
    pub strips: u16,
    pub seps: u16,
    pub folded: bool,
}

impl Place {
    /// The port's x from the dock's first item, for a strip pitch of `pitch` points.
    pub fn x(self, pitch: f32) -> f32 {
        let before = self.strips as f32 * pitch + self.seps as f32 * SEPARATOR;
        if self.folded {
            before + SEPARATOR * 0.5
        } else {
            before + (pitch - 2.0) * 0.5
        }
    }
}

/// An edge end that is the master, in [`Desk::ends`].
pub const MASTER_END: u32 = u32::MAX;

/// The width of a group separator, in points at 100 %.
pub const SEPARATOR: f32 = 12.0; // r40:tymp-ui — a band's gap (the groups sheets)
/// The `+` after the last strip of the middle.
pub const ADD: f32 = 24.0;
/// r51:desk — docked, the `+` is the board's 28-pt boxed key (board «Calma que se lee», 1b).
pub const ADD_DOCKED: f32 = 36.0;
/// r51:desk — the boxed key's side.
pub const ADD_KEY: f32 = 28.0;

#[derive(Debug, Default)]
pub struct Desk {
    /// r51:desk — the desk shares the window with the arrangement drawn above it ([`docked`]),
    /// set by the view before each refresh.
    pub docked: bool,
    revision: Option<u64>,
    locale: Option<crate::i18n::Locale>,
    strips: usize,
    pub left: Vec<Item>,
    pub middle: Vec<Item>,
    pub right: Vec<Item>,
    /// Per project strip.
    pub info: Vec<Info>,
    /// Per project strip: where its port is.
    pub place: Vec<Place>,
    /// Every route once (`routing::edges`), in the project's order.
    pub edges: Vec<Edge>,
    /// Per edge: the project indices of its source and destination (`MASTER_END` for
    /// the master), so a frame never searches the strips.
    pub ends: Vec<(u32, u32)>,
    /// Per project strip: the index in `edges` of its output; its sends follow in order.
    pub first_edge: Vec<u32>,
    /// Per edge: a sounding send to where the output already reaches (answer 5).
    pub doubled: Vec<bool>,
    /// Per project strip, and the master's: the chain in one line ("EQ · Comp · +1"),
    /// empty without inserts.
    pub chain: Vec<String>,
    pub master_chain: String,
    /// Per project strip: the VCAs' marks (round 36, ADR 0093).
    pub vca_marks: Vec<super::vca_ui::VcaMark>, // r36:mix
    /// The most sends any strip has: the Extra large send list's rows follow it.
    pub most_sends: usize,
    pub any_solo: bool,
    pub any_muted: bool,
    /// Per project strip, and the master's: its inserts as the strip lists them (round 39,
    /// des-mixer: the insert rows in the strip).
    pub inserts: Vec<Vec<Insert>>,
    pub master_inserts: Vec<Insert>,
    /// Per project strip: how many routes leave it (option C's "3 routes").
    pub routes_out: Vec<u16>,
    /// Per project strip: how many strips send into it, and how many output into it.
    pub sends_in: Vec<u16>,
    pub outputs_in: Vec<u16>,
    /// Per project strip: silent because another strip is soloed (not its own mute).
    pub silenced: Vec<bool>,
    /// Per project strip: its tracks have an input (its arm key shows).
    pub armable: Vec<bool>,
    /// r50:desk — per project strip: how its tracks with an input are heard; none, no key.
    pub heard: Vec<Option<super::monitor::Heard>>,
    /// Per project strip a VCA reaches: what the VCAs add to its fader, in dB (the tick
    /// across its groove).
    pub vca_offset: Vec<Option<f32>>,
    /// Per project strip, and the master's: the EQ the strip's thumbnail draws — its own
    /// three bands and its playing Aequalis inserts — sampled at [`EQ_PTS`] points, worked
    /// out again only when what it is made of changes (round 39, des-mixer's EQ row).
    pub eq: Vec<EqThumb>,
    pub master_eq: EqThumb,
    /// Per project strip: anything feeds it (`routing::is_fed`) — no Route here plate.
    pub fed: Vec<bool>,
    /// Where the send arrows were worked out for: (revision, selected strip).
    routes_for: Option<(u64, Option<StripId>)>,
    /// Per project strip: routing the selected strip into it would close a loop.
    pub would_cycle: Vec<bool>,
    stack: Vec<usize>,
    /// The right dock's strips and separators as docked (whether pinned or not).
    right_docked: (u16, u16),
    /// The right dock scrolls with the middle (the desk too narrow for it beside the
    /// master and the left dock: final review), and what the lists were built for.
    unpin_right: bool,
    built_unpinned: Option<bool>,
    /// r48:desk — the user unfolded the empty strips (until the setting changes), and what
    /// the lists were folded for.
    pub unfolded: bool,
    built_fold: Option<(bool, Option<StripId>)>,
    /// r40:tymp-ui — the instruments' families (their strips grouped under a band).
    pub fam: super::group::Families,
}

impl Desk {
    /// r51:desk — the `+` column's width: wider docked, where it holds the boxed key.
    pub fn add_w(&self) -> f32 {
        if self.docked {
            ADD_DOCKED
        } else {
            ADD
        }
    }

    /// Bring the cache up to date with the project; a no-op while nothing changed.
    pub fn refresh(&mut self, app: &CantusApp) {
        let rev = app.bus.revision();
        let p = app.project();
        let locale = crate::i18n::locale();
        // r48:desk — *Empty strips: fold*.
        // r51:desk — docked under the arrangement, folded until the user chooses.
        let wants = app.settings.look.desk.empties(self.docked)
            == crate::views::owner_look_desk::EmptyStrips::Fold;
        self.unfolded &= wants;
        let fold = (wants && !self.unfolded, app.selected_strip);
        let refold = match self.built_fold {
            Some(was) => was.0 != fold.0 || (fold.0 && was.1 != fold.1),
            None => fold.0,
        };
        if self.revision != Some(rev)
            || self.strips != p.strips.len()
            || self.locale != Some(locale)
            || self.built_unpinned != Some(self.unpin_right)
            || refold
        {
            self.rebuild(app);
            if fold.0 {
                self.fold_unused(fold.1);
            }
            self.built_fold = Some(fold);
            self.revision = Some(rev);
            self.strips = p.strips.len();
            self.locale = Some(locale);
        }
        let key = (rev, app.selected_strip);
        if self.routes_for != Some(key) {
            self.routes(app);
            self.routes_for = Some(key);
        }
    }

    /// The width the right dock takes pinned, at `pitch`.
    pub fn right_docked_width(&self, pitch: f32) -> f32 {
        f32::from(self.right_docked.0) * pitch + f32::from(self.right_docked.1) * SEPARATOR
    }

    /// Let the right dock scroll with the middle (or pin it again); returns whether that
    /// changed — the lists are rebuilt on the next [`Self::refresh`].
    pub fn set_unpinned(&mut self, unpin: bool) -> bool {
        std::mem::replace(&mut self.unpin_right, unpin) != unpin
    }

    /// r48:desk — fold the unused strips after the middle's last used one (the chosen one
    /// counts as used) into one column, where there are two or more.
    fn fold_unused(&mut self, selected: Option<StripId>) {
        let mut first = None;
        let mut count = 0;
        for item in self.middle.iter().rev() {
            match *item {
                Item::Strip(id, i) if self.unused(i) && selected != Some(id) => {
                    first = Some(i);
                    count += 1;
                }
                _ => break,
            }
        }
        // r51:window (ADR 0198, board 1b): the right dock's places that nothing uses
        // (a new song's last three, waiting for returns) are empty strips too; where they
        // all are and follow the middle's run, they fold with it — not left pinned at the
        // desk's far edge past a gap, the fold and the add key between.
        let mut taken = 0;
        let right: Vec<usize> = self
            .right
            .iter()
            .filter_map(|it| match *it {
                Item::Strip(id, i) if self.unused(i) && selected != Some(id) => Some(i),
                Item::Strip(..) => Some(usize::MAX),
                _ => None,
            })
            .collect();
        let after = match self.middle.iter().rev().find_map(|it| match *it {
            Item::Strip(_, i) => Some(i),
            _ => None,
        }) {
            _ if count > 0 => first.map(|f| f + count),
            Some(last) => Some(last + 1),
            None => None,
        };
        let follows = !right.is_empty()
            && after.is_some_and(|a| right.iter().enumerate().all(|(k, &i)| i == a + k));
        if follows {
            taken = right.len();
            first = first.or(after);
            count += taken;
        }
        if let Some(first) = first.filter(|_| count >= 2) {
            let keep = self.middle.len() - (count - taken);
            self.middle.truncate(keep);
            self.middle.push(Item::Fold { first, count });
            if taken > 0 {
                self.right.clear();
                self.right_docked = (0, 0);
            }
        }
    }

    fn rebuild(&mut self, app: &CantusApp) {
        let p = app.project();
        self.fam.build(p); // r40:tymp-ui
        self.place.clear();
        self.place.resize(
            p.strips.len(),
            Place {
                dock: Dock::Middle,
                strips: 0,
                seps: 0,
                folded: false,
            },
        );
        for (dock, items) in [
            (Dock::Left, &mut self.left),
            (Dock::Middle, &mut self.middle),
            (Dock::Right, &mut self.right),
        ] {
            items.clear();
            // r40:tymp-ui — bands: gaps round each top-level band, a folded band as its one
            // strip, what it folds placed at it (`mixer_group::lay`).
            super::group::lay(&self.fam, p, dock, items, &mut self.place);
        }
        // The right dock as docked; where the desk has no room for it pinned, after the
        // middle's last item, scrolling with it.
        let count = |items: &[Item]| {
            items.iter().fold((0u16, 0u16), |(st, se), i| match i {
                Item::Strip(..) | Item::Fold { .. } => (st + 1, se),
                Item::Separator(_) | Item::Gap => (st, se + 1),
            })
        };
        self.right_docked = count(&self.right);
        self.built_unpinned = Some(self.unpin_right);
        if self.unpin_right && !self.right.is_empty() {
            let (strips, seps) = count(&self.middle);
            for place in self.place.iter_mut().filter(|p| p.dock == Dock::Right) {
                place.dock = Dock::Middle;
                place.strips += strips;
                place.seps += seps;
            }
            let right = std::mem::take(&mut self.right);
            self.middle.extend(right);
        }
        self.info.clear();
        super::vca_ui::marks(p, &mut self.vca_marks); // r36:mix
        self.fed.clear();
        self.fed
            .extend(p.strips.iter().map(|s| routing::is_fed(p, s.id)));
        routing::edges_into(p, &mut self.edges);
        let index = |id: StripId| p.strip_index(id).map_or(MASTER_END, |i| i as u32);
        self.ends.clear();
        self.ends
            .extend(self.edges.iter().map(|e| (index(e.from), index(e.to))));
        self.first_edge.clear();
        self.first_edge.extend(
            self.edges
                .iter()
                .enumerate()
                .filter(|(_, e)| e.kind == EdgeKind::Output)
                .map(|(i, _)| i as u32),
        );
        self.doubled.clear();
        self.doubled.extend(
            self.edges.iter().map(|e| {
                matches!(e.kind, EdgeKind::Send { .. }) && routing::doubled(p, e.from, e.to)
            }),
        );
        self.chain.clear();
        self.chain
            .extend(p.strips.iter().map(|s| chain_text(&s.effects)));
        self.master_chain = chain_text(&p.master.effects);
        self.inserts.clear();
        self.inserts
            .extend(p.strips.iter().map(|s| inserts_of(p, &s.effects)));
        self.master_inserts = inserts_of(p, &p.master.effects);
        // How many routes leave each strip: its output to a strip, its sends, its keys.
        self.routes_out.clear();
        self.routes_out.extend(p.strips.iter().map(|s| {
            let keys = p
                .strips
                .iter()
                .filter(|o| o.effects.iter().any(|e| e.sidechain == Some(s.id)))
                .count()
                // r41:key-wiring — and the instruments it keys (ADR 0154).
                + p.tracks.iter().filter(|t| t.key() == Some(s.id)).count();
            (usize::from(s.output.is_some()) + s.sends.len() + keys) as u16
        }));
        self.sends_in.clear();
        self.sends_in.resize(p.strips.len(), 0);
        self.outputs_in.clear();
        self.outputs_in.resize(p.strips.len(), 0);
        for s in &p.strips {
            if let Some(i) = s.output.and_then(|o| p.strip_index(o)) {
                self.outputs_in[i] += 1;
            }
            for send in &s.sends {
                if let Some(i) = p.strip_index(send.to) {
                    self.sends_in[i] += 1;
                }
            }
        }
        let soloed: Vec<StripId> = p.strips.iter().filter(|s| s.soloed).map(|s| s.id).collect();
        self.silenced.clear();
        self.silenced.extend(p.strips.iter().map(|s| {
            !soloed.is_empty()
                && !s.soloed
                && !s.muted
                && !s.feeds().any(|t| soloed.contains(&t))
                && !p
                    .strips
                    .iter()
                    .any(|o| o.soloed && o.feeds().any(|t| t == s.id))
        }));
        self.eq.resize(p.strips.len(), EqThumb::default());
        for (t, s) in self.eq.iter_mut().zip(&p.strips) {
            t.update(Some(&s.eq), &s.effects);
        }
        self.master_eq.update(None, &p.master.effects);
        self.vca_offset.clear();
        self.vca_offset
            .extend(p.strips.iter().enumerate().map(|(i, s)| {
                let governed = self.vca_marks.get(i).is_some_and(|m| m.governed > 0);
                governed.then(|| {
                    p.vca_governing(s.id)
                        .iter()
                        .filter_map(|v| p.strip(*v))
                        .map(|v| v.gain_db)
                        .sum()
                })
            }));
        self.armable.clear();
        self.armable.extend(
            p.strips
                .iter()
                .map(|s| p.tracks_on_strip(s.id).next().is_some()),
        );
        self.heard.clear(); // r50:desk
        self.heard
            .extend(p.strips.iter().map(|s| super::monitor::of(p, s.id)));
        self.most_sends = 0;
        self.any_solo = false;
        self.any_muted = false;
        for s in &p.strips {
            let first = p.tracks.iter().position(|t| t.strip == Some(s.id));
            let label = if !s.name.is_empty() {
                Label::Own
            } else if let Some(i) = first {
                Label::Track(i)
            } else {
                Label::None
            };
            let color = s
                .color
                .or_else(|| first.map(|i| p.tracks[i].color))
                .or_else(|| s.group.and_then(|g| p.strip_group(g)).map(|g| g.color));
            let glyph = p
                .tracks
                .iter()
                .filter(|t| t.strip == Some(s.id))
                .find_map(|t| t.glyph.as_deref())
                .and_then(crate::views::track_glyphs::by_id);
            // r45:looks — ADR 0177 §5: the first track playing into the strip (directly or
            // through its instrument's own outputs, a kit's pads), in the arrangement's
            // order, gives its icon: the one the user chose, else its type's.
            let lead = p.tracks_on_strip(s.id).next().map(|t| {
                t.glyph
                    .as_deref()
                    .and_then(crate::views::track_glyphs::by_id)
                    .map_or(HeadIcon::Kind(t.icon()), HeadIcon::Glyph)
            });
            self.info.push(Info {
                label,
                color,
                goes: s.output.is_some() || !s.sends.is_empty(),
                glyph,
                lead, // r45:looks
            });
            self.most_sends = self.most_sends.max(s.sends.len());
            self.any_solo |= s.soloed;
            self.any_muted |= s.muted;
        }
    }

    /// Which strips the selected strip could not route into without a loop: every strip
    /// that reaches it (through outputs, sends and sidechain keys), and itself. One walk
    /// upstream from the selection, instead of one walk per strip per frame.
    fn routes(&mut self, app: &CantusApp) {
        let p = app.project();
        let n = p.strips.len();
        self.would_cycle.clear();
        self.would_cycle.resize(n, false);
        let Some(sel) = app.selected_strip.and_then(|s| p.strip_index(s)) else {
            return;
        };
        // An edge a → b means "a must be processed before b" (a feeds b, or b's
        // effects are keyed from a). Routing sel → x closes a loop iff x reaches sel.
        self.would_cycle[sel] = true;
        self.stack.clear();
        self.stack.push(sel);
        while let Some(to) = self.stack.pop() {
            let to_id = p.strips[to].id;
            for (from, s) in p.strips.iter().enumerate() {
                if self.would_cycle[from] {
                    continue;
                }
                let feeds = s.feeds().any(|t| t == to_id);
                let keys = p.strips[to].keys().any(|k| k == s.id);
                if feeds || keys {
                    self.would_cycle[from] = true;
                    self.stack.push(from);
                }
            }
        }
    }

    /// A strip's name as the desk shows it, borrowed from the project.
    pub fn name<'a>(&self, app: &'a CantusApp, index: usize) -> &'a str {
        let p = app.project();
        match self.info.get(index).map(|i| i.label) {
            Some(Label::Own) => p.strips.get(index).map_or("", |s| s.name.as_str()),
            Some(Label::Track(t)) => p.tracks.get(t).map_or("", |t| t.name.as_str()),
            _ => "",
        }
    }

    pub fn info(&self, index: usize) -> Option<&Info> {
        self.info.get(index)
    }

    /// Whether anything feeds the strip at `index` (fed when unknown: no plate).
    pub fn fed(&self, index: usize) -> bool {
        self.fed.get(index).copied().unwrap_or(true)
    }

    /// r48:desk — whether nothing uses the strip at `index` yet: nothing plays into it, it
    /// goes nowhere but the master, it has no insert and no name.
    pub fn unused(&self, index: usize) -> bool {
        !self.fed(index)
            && self.inserts.get(index).is_none_or(Vec::is_empty)
            && self
                .info
                .get(index)
                .is_some_and(|i| !i.goes && i.label == Label::None)
    }

    /// The chain line of a strip (`None`: the master's).
    pub fn chain(&self, index: Option<usize>) -> &str {
        match index {
            Some(i) => self.chain.get(i).map_or("", String::as_str),
            None => &self.master_chain,
        }
    }
}

/// The short name an insert goes by in a chain line: "EQ", "Comp", a plug-in's own name.
pub fn short_name(e: &EffectSlot) -> String {
    use cantus_core::EffectKind as K;
    let key = match e.spec.kind {
        K::External => {
            return e
                .spec
                .external
                .as_ref()
                .map(|x| x.name.clone())
                .unwrap_or_default()
        }
        K::Eq => "mixer.chain.eq",
        K::Compressor => "mixer.chain.compressor",
        K::Limiter => "mixer.chain.limiter",
        K::Space => "mixer.chain.space",
        K::Multiband => "mixer.chain.multiband",
        K::DeEsser => "mixer.chain.deesser",
        K::Gate => "mixer.chain.gate",
        K::Saturator => "mixer.chain.saturator",
        K::Stereo => "mixer.chain.stereo",
        K::Maximizer => "mixer.chain.maximizer",
        K::Delay => "mixer.chain.delay",
        K::Reverb => "mixer.chain.reverb",
        K::Chorus => "mixer.chain.concentus",
        K::Flanger => "mixer.chain.flexus",
        K::Phaser => "mixer.chain.phasis",
        K::Tremolo => "mixer.chain.tremor",
        K::Vibrato => "mixer.chain.vibrans",
        K::RingMod => "mixer.chain.anulus",
        K::FreqShift => "mixer.chain.translatio",
        K::VolumeShaper => "mixer.chain.fluctus",
        K::Clipper => "mixer.chain.tonsor",
        K::Transient => "mixer.chain.impetus",
        K::TransientSplit => "mixer.chain.discrimen",
        K::Analyzer => "mixer.chain.speculum",
        K::AutoTune => "mixer.chain.tonus",
        K::Aula => "mixer.chain.aula",                 // r39:conv
        K::AutoFilter => "mixer.chain.cribrum",        // fx:contract
        K::Pedal => "mixer.chain.fragor",              // fx:contract
        K::TimeShaper => "mixer.chain.lapsus",         // fx:contract
        K::LoFi => "mixer.chain.vetus",                // fx:contract
        K::Utility => "mixer.chain.libra",             // fx:contract
        K::Board => "mixer.chain.tabula",              // fx3:contract
        K::PitchShift => "mixer.chain.saltus",         // fx3:contract
        K::Rotary => "mixer.chain.rota",               // fx3:contract
        K::Amp => "mixer.chain.arca",                  // fx3:contract
        K::Vocoder => "mixer.chain.loquax",            // fxa:contract
        K::Glitch => "mixer.chain.fractus",            // fxa:contract
        K::Shimmer => "mixer.chain.caelum",            // fxa:contract
        K::BusCompressor => "mixer.chain.vinculum",    // fxb:contract
        K::ResonanceSuppressor => "mixer.chain.lenis", // fxb:contract
        K::Ducker => "mixer.chain.cedo",               // fxb:contract
        K::Repair => "mixer.chain.purus",              // fxc:contract
        K::Reference => "mixer.chain.comparatio",      // fxc:contract
        K::Enhancer => "mixer.chain.nitor",            // r41:contract
        K::FragorOverdrive => "mixer.chain.fragor_od", // r41:contract
        K::FragorOpAmp => "mixer.chain.fragor_op",     // r41:contract
        K::FragorSilicon => "mixer.chain.fragor_si",   // r41:contract
        K::FragorFuzz => "mixer.chain.fragor_ge",      // r41:contract
        K::FragorMuff => "mixer.chain.fragor_mf",      // r41:contract
        K::Recorder => "mixer.chain.recorder",         // r47:recorder
    };
    crate::i18n::t(key)
}

/// What separates the names in a chain line: a middle dot between thin spaces, so
/// "EQ · Comp · +1" fits a 76-pt strip.
pub const CHAIN_SEP: &str = "\u{2009}\u{b7}\u{2009}";

/// A chain in one line (the owner's answer 7): the first two inserts by their short
/// names, then how many more — "EQ · Comp · +1"; empty without inserts.
pub fn chain_text(effects: &[EffectSlot]) -> String {
    let mut out = String::new();
    for e in effects.iter().take(2) {
        if !out.is_empty() {
            out.push_str(CHAIN_SEP);
        }
        out.push_str(&short_name(e));
    }
    if effects.len() > 2 {
        out.push_str(CHAIN_SEP);
        out.push_str(&format!("+{}", effects.len() - 2));
    }
    out
}

/// r51:desk — the desk shares the window with the arrangement: the arrangement was drawn
/// this pass or the last (`now`), and the desk is on the main surface, not floating.
pub fn docked(app: &CantusApp, now: u64) -> bool {
    use crate::views::workspace::Pane;
    app.session_view
        .arrangement_pass
        .is_some_and(|p| p + 1 >= now)
        // On the main surface: not floating in a window of its own. (Asked of the main
        // surface alone: `Workspace::is_floating` walks every surface through a list it
        // makes, two allocations a frame — found by backtrace in round 51's pass 4.)
        && app
            .workspace
            .dock
            .find_main_surface_tab(&Pane::Mixer)
            .is_some()
}

/// The width of an item at a strip pitch of `pitch` points.
pub fn item_width(item: &Item, pitch: f32) -> f32 {
    match item {
        Item::Separator(_) | Item::Gap => SEPARATOR,
        Item::Strip(..) | Item::Fold { .. } => pitch,
    }
}

/// The width a run of items takes.
pub fn items_width(items: &[Item], pitch: f32) -> f32 {
    items.iter().map(|i| item_width(i, pitch)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::{Command, EffectKind, Send};
    use cantus_engine::EngineHandle;

    #[test]
    fn loops_are_found_by_one_walk_upstream() {
        let mut a = CantusApp::from_parts(None, EngineHandle::dummy(), false);
        let ids: Vec<StripId> = a.project().strips.iter().map(|s| s.id).collect();
        // 1 → 2 (output), 2 sends to 3; select 3: routing 3 into 1, 2 or itself loops.
        a.exec(Command::SetStripOutput {
            id: ids[0],
            output: Some(ids[1]),
        });
        a.set_strip_send(ids[1], Send::new(ids[2]));
        a.end_gesture();
        a.selected_strip = Some(ids[2]);
        let mut d = Desk::default();
        d.refresh(&a);
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(
                d.would_cycle[i],
                a.project().routing_would_cycle(ids[2], Some(*id)) || i == 2,
                "strip {}",
                i + 1
            );
        }
        assert!(d.would_cycle[0] && d.would_cycle[1] && d.would_cycle[2]);
        assert!(!d.would_cycle[3]);
    }

    #[test]
    fn the_desk_is_rebuilt_only_when_the_project_changes() {
        let mut a = CantusApp::from_parts(None, EngineHandle::dummy(), false);
        let mut d = Desk::default();
        d.refresh(&a);
        let n = d.middle.len() + d.left.len() + d.right.len();
        assert_eq!(n, a.project().strips.len());
        let rev = d.revision;
        d.refresh(&a);
        assert_eq!(d.revision, rev);
        a.add_strip();
        d.refresh(&a);
        assert_eq!(
            d.middle.len() + d.left.len() + d.right.len(),
            a.project().strips.len()
        );
    }

    /// The band's inputs, per revision: every route once with the doubled flag, each
    /// strip's place in its dock (a folded member at its separator), the port fill, the
    /// chain line and the send list's depth.
    #[test]
    fn edges_places_and_chains_follow_the_project() {
        crate::i18n::default_thread_locale(crate::i18n::Locale::En);
        let mut a = CantusApp::from_parts(None, EngineHandle::dummy(), false);
        let ids: Vec<StripId> = a.project().strips.iter().map(|s| s.id).collect();
        // 1 → 2 by its output, and a send 1 → 3 (2 does not reach 3: not doubled);
        // 2 sends to 3 and 1's output reaches 3 through 2... only once 2 sends there:
        // then 1's send to 3 is doubled.
        a.exec(Command::SetStripOutput {
            id: ids[0],
            output: Some(ids[1]),
        });
        a.set_strip_send(ids[0], Send::new(ids[2]));
        a.end_gesture();
        let mut d = Desk::default();
        d.refresh(&a);
        assert_eq!(d.edges, routing::edges(a.project()));
        let send = d
            .edges
            .iter()
            .position(|e| e.from == ids[0] && e.to == ids[2])
            .unwrap();
        assert!(!d.doubled[send]);
        a.set_strip_send(ids[1], Send::new(ids[2]));
        a.end_gesture();
        d.refresh(&a);
        let send = d
            .edges
            .iter()
            .position(|e| e.from == ids[0] && e.to == ids[2])
            .unwrap();
        assert!(d.doubled[send], "the return hears strip 1 twice");
        assert!(d.info[0].goes && d.info[1].goes && !d.info[3].goes);
        assert_eq!(d.most_sends, 1);
        // Places: strip 4 has three strips before it in the middle.
        let p4 = d.place[3];
        assert_eq!(
            (p4.dock, p4.strips, p4.seps, p4.folded),
            (Dock::Middle, 3, 0, false)
        );
        assert_eq!(p4.x(32.0), 3.0 * 32.0 + 15.0);
        // A chain line.
        a.add_effect(ids[0], EffectKind::Eq);
        a.add_effect(ids[0], EffectKind::Compressor);
        a.add_effect(ids[0], EffectKind::Limiter);
        d.refresh(&a);
        assert_eq!(
            d.chain(Some(0)),
            format!("EQ{CHAIN_SEP}Comp{CHAIN_SEP}+1"),
            "the owner's example"
        );
        assert_eq!(d.chain(Some(1)), "");
    }

    /// r39:lo-mixer — Large's band dots sit on the strip's real bands: a strip whose EQ is
    /// not flat puts its three dots at its bands' frequencies (by octaves over 20 Hz …
    /// 20 kHz), moved when a band moves; a flat strip has none; an EQ insert's playing
    /// bands take their place when the strip's own EQ is flat.
    #[test]
    fn the_band_dots_follow_the_strips_real_bands() {
        use cantus_core::EqField;
        let mut a = CantusApp::from_parts(None, EngineHandle::dummy(), false);
        let id = a.project().strips[0].id;
        let mut d = Desk::default();
        d.refresh(&a);
        assert!(!d.eq[0].shaped, "flat at first");
        assert_eq!(d.eq[0].dots, [None; 3], "a flat strip has no dots");
        for (band, gain) in [(0u8, 2.0f32), (1, -2.5), (2, 1.6)] {
            a.exec(Command::SetStripEq {
                id,
                band,
                field: EqField::Gain,
                value: gain,
            });
        }
        a.exec(Command::SetStripEq {
            id,
            band: 1,
            field: EqField::Freq,
            value: 632.0,
        });
        d.refresh(&a);
        let t = d.eq[0];
        assert!(t.shaped, "the EQ shapes it");
        let at = |hz: f32| (hz / 20.0).log10() / 3.0;
        for (dot, hz) in t.dots.iter().zip([100.0f32, 632.0, 8_000.0]) {
            let f = dot.expect("a dot per band");
            assert!((f - at(hz)).abs() < 1e-4, "{f} at {hz} Hz");
        }
        // The curve dips where the bell is: the sample nearest the dot is the lowest.
        let i = (t.dots[1].unwrap() * (EQ_PTS - 1) as f32).round() as usize;
        let low = (0..EQ_PTS)
            .min_by(|x, y| t.db[*x].total_cmp(&t.db[*y]))
            .unwrap();
        assert!(i.abs_diff(low) <= 2, "the bell's dot {i} at the dip {low}");
        // Flat again, an EQ insert's bands lead the dots.
        for band in 0..3u8 {
            a.exec(Command::SetStripEq {
                id,
                band,
                field: EqField::Gain,
                value: 0.0,
            });
        }
        a.add_effect(id, EffectKind::Eq);
        d.refresh(&a);
        let spec = &a.project().strips[0].effects[0].spec;
        let want: Vec<f32> = cantus_engine::eq_bands(spec)
            .iter()
            .filter(|b| b.active)
            .take(3)
            .map(|b| at(b.freq.max(20.0)))
            .collect();
        let got: Vec<f32> = d.eq[0].dots.iter().flatten().copied().collect();
        assert_eq!(
            got.len(),
            want.len(),
            "a dot per playing band of the insert"
        );
        for (g, w) in got.iter().zip(&want) {
            assert!((g - w.clamp(0.0, 1.0)).abs() < 1e-4);
        }
    }
}
