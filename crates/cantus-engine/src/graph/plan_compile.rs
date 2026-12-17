//! [`GraphPlan::compile_into`]: the snapshot's routing, resolved into nodes, canonical
//! input lists and dependency edges, exactly as the serial engine routed it.

use super::*;

impl GraphPlan {
    /// Compile `snap` into this plan, reusing its memory: allocation-free when the plan was
    /// made by [`GraphPlan::new`] (every array was given the largest size it can need).
    pub fn compile_into(&mut self, snap: &Snapshot) {
        self.key = topology_key(snap);
        let tracks = snap.tracks.len().min(MAX_TRACKS);
        let strips = snap.strips.len().min(MAX_STRIPS);
        self.tracks = tracks;
        self.strips = strips;
        self.refused_tracks = snap.tracks.len() - tracks;
        self.refused_strips = snap.strips.len() - strips;
        let sc = &mut self.scratch;

        // The order: each strip the engine holds, once.
        sc.pos.clear();
        sc.pos.resize(strips, NONE);
        self.order.clear();
        for &si in &snap.strip_order {
            if si < strips && sc.pos[si] == NONE {
                sc.pos[si] = self.order.len() as u16;
                self.order.push(si as u16);
            }
        }
        // Ids to indices, for the keys and the note sources.
        sc.strip_ids.clear();
        for (si, st) in snap.strips.iter().take(strips).enumerate() {
            sc.strip_ids.insert(st.id.0, si as u16);
        }
        sc.track_ids.clear();
        for (ti, t) in snap.tracks.iter().take(tracks).enumerate() {
            sc.track_ids.insert(t.id.0, ti as u16);
        }
        // r41:fides-input — each track's key (ADR 0154), honoured when its strip is
        // processed, runs, and comes before the strip the track plays into (a loop a
        // hand-edited file could hold is heard as silence, as an insert's later key is). A
        // track with outputs of its own, or one, is never keyed (no such instrument takes
        // a key).
        self.track_keys.clear();
        for t in snap.tracks.iter().take(tracks) {
            let k = t
                .sidechain
                .and_then(|id| sc.strip_ids.get(id.0))
                .filter(|&k| {
                    let kp = sc.pos[k as usize];
                    let before = match t.strip {
                        Some(d) if d < strips => sc.pos[d] == NONE || sc.pos[d] > kp,
                        _ => true,
                    };
                    kp != NONE
                        && before
                        && !t.rest
                        && !snap.strips[k as usize].rest
                        && t.tap.is_none()
                        && t.buses.is_empty()
                });
            self.track_keys.push(k.unwrap_or(NONE));
        }
        // r50:notes — what each track runs after: the track whose notes it takes (ADR 0191)
        // or, a tap, its instrument's; and the strips its own instrument and theirs hear. A
        // source that cannot run before the strip the track plays into is not followed (a
        // loop only a file written by hand could hold).
        self.track_from.clear();
        sc.up.clear();
        for (ti, t) in snap.tracks.iter().take(tracks).enumerate() {
            let from = t
                .notes_from
                .and_then(|f| sc.track_ids.get(f.track.0))
                .filter(|&s| {
                    let source = &snap.tracks[s as usize];
                    s as usize != ti && t.tap.is_none() && source.tap.is_none() && !source.rest
                })
                .unwrap_or(NONE);
            let tap = t.tap.map(|x| x.source).filter(|s| *s < tracks && *s != ti);
            self.track_from.push(from);
            sc.up.push(tap.map_or(from, |s| s as u16));
        }
        sc.after.clear();
        for ti in 0..tracks {
            let own = |t: usize| match self.track_keys[t] {
                NONE => 0,
                k => sc.pos[k as usize] + 1,
            };
            let (mut after, mut at, mut steps) = (own(ti), sc.up[ti], 0);
            while at != NONE && steps < tracks {
                after = after.max(own(at as usize));
                at = sc.up[at as usize];
                steps += 1;
            }
            let into = match snap.tracks[ti].strip {
                Some(d) if d < strips => sc.pos[d],
                _ => NONE,
            };
            if at != NONE || (into != NONE && into < after) {
                self.track_from[ti] = NONE;
                sc.up[ti] = NONE;
                after = own(ti);
            }
            sc.after.push(after);
        }
        // Nodes: the tracks, the strips in order — each followed by the tracks that run after
        // it — and the master. Within a group a track comes after the one it runs after, and
        // the rest in the snapshot's order.
        self.nodes.clear();
        self.track_nodes.clear();
        self.track_nodes.resize(tracks, NONE);
        self.strip_nodes.clear();
        let (nodes, track_nodes) = (&mut self.nodes, &mut self.track_nodes);
        let (up, after) = (&sc.up, &sc.after);
        let mut group = |place: u16, nodes: &mut Vec<NodeRef>| {
            for ti in 0..tracks {
                while after[ti] == place && track_nodes[ti] == NONE {
                    // The furthest up its line still waiting in this group.
                    let mut t = ti;
                    for _ in 0..tracks {
                        let u = up[t];
                        if u == NONE
                            || after[u as usize] != place
                            || track_nodes[u as usize] != NONE
                        {
                            break;
                        }
                        t = u as usize;
                    }
                    track_nodes[t] = nodes.len() as u16;
                    nodes.push(NodeRef::Track(t as u16));
                }
            }
        };
        group(0, nodes);
        let waiting = after.iter().any(|a| *a > 0);
        for (place, &si) in self.order.iter().enumerate() {
            self.strip_nodes.push(nodes.len() as u16);
            nodes.push(NodeRef::Strip(si));
            if waiting {
                group(place as u16 + 1, nodes);
            }
        }
        nodes.push(NodeRef::Master);
        let count = self.nodes.len();
        let master = (count - 1) as u16;
        // Freezing (ADR 0064): a resting node is not run, and nothing gathers from it; a
        // strip playing its render gathers nothing at all.
        self.rest.clear();
        self.rest.extend(self.nodes.iter().map(|r| match *r {
            NodeRef::Track(t) => snap.tracks[t as usize].rest,
            NodeRef::Strip(s) => snap.strips[s as usize].rest,
            NodeRef::Master => false,
        }));
        let pos = &sc.pos;
        let strip_nodes = &self.strip_nodes;
        let track_nodes = &self.track_nodes;
        let frozen = |si: usize| snap.strips[si].frozen.as_ref().is_some_and(|f| f.plays());
        // A strip's node, or NONE when it is not in the order (never processed) or gathers
        // nothing (frozen).
        let node_of = |si: usize| -> u16 {
            match pos.get(si) {
                Some(&p) if p != NONE && !frozen(si) => strip_nodes[p as usize],
                _ => NONE,
            }
        };
        let node_any = |si: usize| -> u16 {
            match pos.get(si) {
                Some(&p) if p != NONE => strip_nodes[p as usize],
                _ => NONE,
            }
        };

        // Every audio source in canonical order, and the node it reaches (NONE: lost).
        sc.src.clear();
        sc.dest.clear();
        for (ti, t) in snap.tracks.iter().take(tracks).enumerate() {
            // A strip the engine does not hold resolves to none: the master, as before.
            let d = match t.strip {
                _ if t.rest => NONE,
                Some(si) if si < strips => node_of(si),
                _ => master,
            };
            sc.src.push(Input::Track(ti as u16));
            sc.dest.push(d);
        }
        for (place, &si) in self.order.iter().enumerate() {
            let si = si as usize;
            let st = &snap.strips[si];
            let me = strip_nodes[place];
            // Into a strip processed after this one, or lost (and nothing from a resting
            // strip).
            let later = |d: u16| {
                if d != NONE && d > me && !st.rest {
                    d
                } else {
                    NONE
                }
            };
            let out = match st.output {
                _ if st.rest => NONE,
                Some(o) if o < strips => later(node_of(o)),
                _ => master,
            };
            sc.src.push(Input::Out(si as u16));
            sc.dest.push(out);
            let mut k = 0usize;
            for (to, _, _) in &st.sends {
                if k >= MAX_SENDS_PER_STRIP {
                    break;
                }
                if *to < strips && *to != si {
                    sc.src.push(Input::Send(si as u16, k as u8));
                    sc.dest.push(later(node_of(*to)));
                    k += 1;
                }
            }
        }
        // A stable counting sort by destination: every node's inputs keep the canonical
        // order of the sources.
        self.input_start.clear();
        self.input_start.resize(count + 1, 0);
        for &d in &sc.dest {
            if d != NONE {
                self.input_start[d as usize + 1] += 1;
            }
        }
        for n in 0..count {
            self.input_start[n + 1] += self.input_start[n];
        }
        sc.fill.clear();
        sc.fill.extend_from_slice(&self.input_start[..count]);
        self.inputs.clear();
        self.inputs
            .resize(self.input_start[count] as usize, Input::Track(0));
        for (s, &d) in sc.src.iter().zip(&sc.dest) {
            if d != NONE {
                let at = &mut sc.fill[d as usize];
                self.inputs[*at as usize] = *s;
                *at += 1;
            }
        }

        // Dependencies: every input, plus each insert's key strip and note track, and each
        // instrument's key strip.
        sc.edges.clear();
        sc.stamp.clear();
        sc.stamp.resize(count, NONE);
        for n in 0..count {
            let to = n as u16;
            let edge = |from: u16, stamp: &mut Vec<u16>, edges: &mut Vec<(u16, u16)>| {
                if from != NONE && from < to && stamp[from as usize] != to {
                    stamp[from as usize] = to;
                    edges.push((from, to));
                }
            };
            for i in &self.inputs[self.input_start[n] as usize..self.input_start[n + 1] as usize] {
                let from = match *i {
                    Input::Track(t) => track_nodes[t as usize],
                    Input::Out(s) | Input::Send(s, _) => node_any(s as usize),
                };
                edge(from, &mut sc.stamp, &mut sc.edges);
            }
            let effects = match self.nodes[n] {
                // r37:drums — a tap waits for its source, which renders its bus (ADR 0100).
                NodeRef::Track(t) => {
                    if let Some(src) = snap.tracks[t as usize].tap.map(|x| x.source) {
                        if src < tracks && !snap.tracks[src].rest {
                            edge(track_nodes[src], &mut sc.stamp, &mut sc.edges);
                        }
                    }
                    // r50:notes — the track whose notes it takes runs first (ADR 0191).
                    let from = self.track_from[t as usize];
                    if from != NONE {
                        edge(track_nodes[from as usize], &mut sc.stamp, &mut sc.edges);
                    }
                    // r41:fides-input — the strip its instrument hears runs first.
                    let k = self.track_keys[t as usize];
                    if k != NONE {
                        edge(node_any(k as usize), &mut sc.stamp, &mut sc.edges);
                    }
                    continue;
                }
                // A resting strip runs nothing and waits for nothing.
                NodeRef::Strip(s) if snap.strips[s as usize].rest => continue,
                NodeRef::Strip(s) => &snap.strips[s as usize].effects,
                NodeRef::Master => &snap.master_effects,
            };
            for e in effects.iter() {
                // A key from a strip processed later is silence, not a dependency; nor is
                // one from a resting strip (it makes none).
                if let Some(k) = e.sidechain.and_then(|id| sc.strip_ids.get(id.0)) {
                    if !snap.strips[k as usize].rest {
                        edge(node_any(k as usize), &mut sc.stamp, &mut sc.edges);
                    }
                }
                if let Some(t) = e.midi_from.and_then(|id| sc.track_ids.get(id.0)) {
                    if !snap.tracks[t as usize].rest {
                        // r50:notes — by its node: the track's number is its node's only
                        // while no track is keyed or takes another's notes.
                        let node = track_nodes[t as usize];
                        edge(node, &mut sc.stamp, &mut sc.edges);
                    }
                }
            }
        }
        // Successor lists by a counting sort on the source; predecessor counts.
        self.succ_start.clear();
        self.succ_start.resize(count + 1, 0);
        self.preds.clear();
        self.preds.resize(count, 0);
        for &(from, to) in &sc.edges {
            self.succ_start[from as usize + 1] += 1;
            self.preds[to as usize] += 1;
        }
        for n in 0..count {
            self.succ_start[n + 1] += self.succ_start[n];
        }
        sc.fill.clear();
        sc.fill.extend_from_slice(&self.succ_start[..count]);
        self.succs.clear();
        self.succs.resize(sc.edges.len(), 0);
        for &(from, to) in &sc.edges {
            let at = &mut sc.fill[from as usize];
            self.succs[*at as usize] = to as u32;
            *at += 1;
        }
    }
}
