//! Invariant from idea.md §6: for any command sequence, undo-all must restore the exact
//! initial state, and redo-all must restore the final state. Commands are generated
//! randomly (deterministic seed) from every origin, including AI and MCP.

use cantus_core::*;

/// Tiny deterministic PRNG so the test needs no external crate and failures reproduce.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    fn f32(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (self.next() % 10_000) as f32 / 10_000.0 * (hi - lo)
    }
}

/// The seeds a fuzz runs: `default`, or `CANTUS_FUZZ_SEEDS` — `a..=b` or one seed — to run
/// many more by hand (`CANTUS_FUZZ_SEEDS=1..=2000 cargo test -p cantus-core --test
/// undo_invariants`), or the one that failed. A fuzz's draws shift whenever an arm is added,
/// so a bug a few seeds hid can surface on any later change (round 41: seed 33).
fn fuzz_seeds(default: std::ops::RangeInclusive<u64>) -> std::ops::RangeInclusive<u64> {
    let Ok(v) = std::env::var("CANTUS_FUZZ_SEEDS") else {
        return default;
    };
    let v = v.trim();
    let parse = |t: &str| {
        t.trim()
            .parse::<u64>()
            .unwrap_or_else(|_| panic!("CANTUS_FUZZ_SEEDS: {v:?} is not `a..=b` or a seed"))
    };
    match v.split_once("..=") {
        Some((a, b)) => parse(a)..=parse(b),
        None => parse(v)..=parse(v),
    }
}

fn random_command(rng: &mut Lcg, project: &mut Project) -> Command {
    let tracks = project.tracks.len();
    match rng.below(50) {
        0 => Command::SetTempo {
            bpm: rng.f32(20.0, 300.0) as f64,
        },
        1 => {
            let mut t = project.make_track(format!("T{}", project.next_id));
            // Every third new track is a kit, so the pad commands below have something to
            // act on and the two instrument variants are both exercised by the fuzz.
            if rng.below(3) == 0 {
                t.instrument = InstrumentSpec::Pulsus(PulsusParams::default());
            }
            Command::InsertTrack {
                index: rng.below(tracks as u64 + 1) as usize,
                track: Box::new(t),
            }
        }
        2 if tracks > 0 => Command::RemoveTrack {
            id: project.tracks[rng.below(tracks as u64) as usize].id,
        },
        3 if tracks > 0 => {
            let id = project.tracks[rng.below(tracks as u64) as usize].id;
            Command::SetTrackGain {
                id,
                gain_db: rng.f32(-96.0, 12.0),
            }
        }
        4 if tracks > 0 => {
            let id = project.tracks[rng.below(tracks as u64) as usize].id;
            Command::SetTrackSolo {
                id,
                soloed: rng.below(2) == 1,
            }
        }
        5 if tracks > 0 => {
            let id = project.tracks[rng.below(tracks as u64) as usize].id;
            let clip = project.make_clip(
                "c",
                Ticks::beats(rng.below(32) as i64),
                Ticks::beats(1 + rng.below(8) as i64),
            );
            Command::InsertClip {
                track: id,
                clip: Box::new(clip),
            }
        }
        6..=8 if tracks > 0 => {
            let t = &project.tracks[rng.below(tracks as u64) as usize];
            let tid = t.id;
            if t.clips.is_empty() {
                return Command::SetTrackPan {
                    id: tid,
                    pan: rng.f32(-1.0, 1.0),
                };
            }
            let c = &t.clips[rng.below(t.clips.len() as u64) as usize];
            let cid = c.id;
            match rng.below(3) {
                0 => {
                    let n = (0..1 + rng.below(4))
                        .map(|_| {
                            let start = Ticks(rng.below(4000) as i64);
                            let len = Ticks(1 + rng.below(2000) as i64);
                            let pitch = rng.below(128) as u8;
                            let vel = 1 + rng.below(127) as u8;
                            project.make_note(start, len, pitch, vel)
                        })
                        .collect();
                    Command::InsertNotes {
                        track: tid,
                        clip: cid,
                        notes: n,
                    }
                }
                1 if !c.notes.is_empty() => {
                    let ids = c.notes.iter().take(2).map(|n| n.id).collect();
                    Command::RemoveNotes {
                        track: tid,
                        clip: cid,
                        ids,
                    }
                }
                _ if !c.notes.is_empty() => {
                    let mut n = c.notes[0].clone();
                    n.start = Ticks(rng.below(4000) as i64);
                    n.pitch = rng.below(128) as u8;
                    Command::SetNotes {
                        track: tid,
                        clip: cid,
                        notes: vec![n],
                    }
                }
                _ => Command::SetClipName {
                    track: tid,
                    clip: cid,
                    name: "x".into(),
                },
            }
        }
        9 if tracks > 0 => {
            let id = project.tracks[rng.below(tracks as u64) as usize].id;
            let param = FirmusParam::ALL[rng.below(FirmusParam::ALL.len() as u64) as usize];
            Command::SetInstrumentParam {
                track: id,
                param: param.into(),
                value: rng.f32(-100.0, 30_000.0),
            }
        }
        10 if tracks > 1 => {
            let id = project.tracks[rng.below(tracks as u64) as usize].id;
            Command::MoveTrack {
                id,
                index: rng.below(tracks as u64) as usize,
            }
        }
        11 => Command::SetLoopRegion {
            region: Some(LoopRegion {
                start: Ticks::beats(rng.below(8) as i64),
                end: Ticks::beats(8 + rng.below(8) as i64),
            }),
        },
        12 => {
            let metronome = rng.below(2) == 1;
            let gain_db = rng.f32(-20.0, 6.0);
            let mut commands = Vec::new();
            // Round 51 (ADR 0201): *Recolour the tracks with the theme*, every track, every
            // strip and every clip of the timeline in one step - from the same draws, as
            // the pattern switch below.
            if metronome {
                let to = |n: usize| Color::PALETTE[(n + gain_db.abs() as usize) % 8];
                for (n, t) in project.tracks.iter().enumerate() {
                    commands.push(Command::SetTrackColor {
                        id: t.id,
                        color: to(n),
                    });
                    commands.extend(t.clips.iter().map(|c| Command::SetClipColor {
                        track: t.id,
                        clip: c.id,
                        color: Some(to(n)),
                    }));
                }
                commands.extend(project.strips.iter().enumerate().map(|(n, s)| {
                    Command::SetStripColor {
                        id: s.id,
                        color: Some(to(n)),
                    }
                }));
            }
            // Round 51 (ADR 0202): the conductor's score moves notes of several clips in one
            // step - again from the draws above. A frozen sound would refuse the whole batch.
            if !metronome {
                for t in project.tracks.iter().filter(|t| t.frozen.is_none()) {
                    let strip = t.strip.and_then(|s| project.strip(s));
                    if strip.is_some_and(|s| s.frozen.is_some()) {
                        continue;
                    }
                    for c in t.clips.iter().filter(|c| !c.notes.is_empty()) {
                        let notes = c.notes.iter().take(3).map(|n| cantus_core::Note {
                            pitch: n.pitch ^ 1,
                            start: n.start + Ticks(gain_db.abs() as i64),
                            ..n.clone()
                        });
                        commands.push(Command::SetNotes {
                            track: t.id,
                            clip: c.id,
                            notes: notes.collect(),
                        });
                    }
                }
            }
            commands.extend([
                Command::SetMetronome { enabled: metronome },
                // Round 28 (ADR 0052): FL's PAT / SONG switch, from draws already made
                // (a new draw would move every later case of the fixed seeds).
                Command::SetPatternMode {
                    on: metronome != (gain_db > 0.0),
                },
                Command::SetMasterGain { gain_db },
            ]);
            Command::Batch {
                label_key: "batch".into(),
                commands,
            }
        }
        // Inserts live on mixer strips. The strip is picked at random from all of them,
        // fed or not: an insert on an empty strip has to be as reversible as any other.
        13 => {
            let strips = project.strips.len();
            let id = project.strips[rng.below(strips as u64) as usize].id;
            // A quarter of them on the master's chain (ADR 0026).
            let id = if rng.below(4) == 0 {
                StripId::MASTER
            } else {
                id
            };
            let kind = fuzz_kind(rng, project);
            let mut slot = project.make_effect(kind);
            if rng.below(4) == 0 {
                // A hosted plug-in (ADR 0019): a record with a state and a value.
                let mut plugin = ExternalPlugin::new(PluginFormat::Clap, "org.fuzz.plugin", "Fuzz");
                plugin.sidechain = rng.below(2) == 1;
                plugin.state = PluginState::new(vec![7; rng.below(5) as usize]);
                plugin.params.insert(0, 0.5);
                slot.spec = EffectSpec::external(plugin);
            }
            let len = project.effects_of(id).unwrap().len();
            Command::InsertEffect {
                strip: id,
                index: rng.below(len as u64 + 1) as usize,
                slot: Box::new(slot),
            }
        }
        14 => {
            let strips = project.strips.len();
            let st = &project.strips[rng.below(strips as u64) as usize];
            // The master's chain as well as the strips' (ADR 0026): every effect command
            // addresses it as `StripId::MASTER`.
            let on_master = rng.below(4) == 0;
            let (host, chain) = if on_master {
                (StripId::MASTER, &project.master.effects)
            } else {
                (st.id, &st.effects)
            };
            match chain.get(rng.below(chain.len().max(1) as u64) as usize) {
                Some(e) => match rng.below(5) {
                    // Round 20: swap the insert for another kind in its place, carrying
                    // over its mix, bypass, key and note source whether the new kind
                    // takes them or not (a refusal must leave nothing behind), now and
                    // then with an id already in the chain.
                    4 => {
                        let kind = fuzz_kind(rng, project);
                        let (effect, mix, bypass, sidechain, midi_from) =
                            (e.id, e.mix, e.bypass, e.sidechain, e.midi_from);
                        let taken = (rng.below(8) == 0)
                            .then(|| chain[rng.below(chain.len() as u64) as usize].id);
                        let mut slot = project.make_effect(kind);
                        slot.mix = mix;
                        slot.bypass = bypass;
                        slot.sidechain = sidechain;
                        slot.midi_from = midi_from;
                        if let Some(id) = taken {
                            slot.id = id;
                        }
                        Command::ReplaceEffect {
                            strip: host,
                            effect,
                            slot: Box::new(slot),
                        }
                    }
                    0 => Command::RemoveEffect {
                        strip: host,
                        effect: e.id,
                    },
                    1 => Command::SetEffectBypass {
                        strip: host,
                        effect: e.id,
                        bypass: rng.below(2) == 1,
                    },
                    2 => Command::MoveEffect {
                        strip: host,
                        effect: e.id,
                        index: rng.below(chain.len() as u64) as usize,
                    },
                    _ => {
                        if on_master && rng.below(8) == 0 {
                            return Command::SetMasterFxEnabled {
                                enabled: rng.below(2) == 1,
                            };
                        }
                        if rng.below(6) == 0 {
                            // Keys: from any strip, itself and loops included, onto any
                            // effect, kinds that take none included.
                            return Command::SetEffectSidechain {
                                strip: host,
                                effect: e.id,
                                source: (rng.below(3) != 0).then(|| {
                                    // The master as a key is always refused (a loop).
                                    if rng.below(8) == 0 {
                                        StripId::MASTER
                                    } else {
                                        project.strips[rng.below(strips as u64) as usize].id
                                    }
                                }),
                            };
                        }
                        if rng.below(8) == 0 {
                            // Notes into effects: from any track, a missing one included,
                            // onto any effect, kinds that take none included (ADR 0022).
                            let source = match rng.below(4) {
                                0 => None,
                                1 => Some(TrackId(9_999)),
                                _ if !project.tracks.is_empty() => Some(
                                    project.tracks[rng.below(project.tracks.len() as u64) as usize]
                                        .id,
                                ),
                                _ => None,
                            };
                            return Command::SetEffectMidiSource {
                                strip: host,
                                effect: e.id,
                                source,
                            };
                        }
                        // r39:conv — Aula's response from a file: set, changed, cleared,
                        // an empty path, and onto kinds that take none.
                        if (e.spec.kind == EffectKind::Aula && rng.below(3) == 0)
                            || rng.below(40) == 0
                        {
                            let ir = match rng.below(4) {
                                0 => None,
                                1 => Some(Box::new(cantus_core::IrFile::new(""))),
                                n => Some(Box::new(cantus_core::IrFile {
                                    path: format!("irs/hall {n}.wav"),
                                    pack: (n == 3).then(|| "cantus-irs".to_string()),
                                })),
                            };
                            return Command::SetEffectIr {
                                strip: host,
                                effect: e.id,
                                ir,
                                pedal: None, // fx3:contract
                            };
                        }
                        // fxc:comparatio — Comparatio's reference track, a file by path
                        // through the same command: set, swapped, cleared, an empty path.
                        if e.spec.kind == EffectKind::Reference && rng.below(3) == 0 {
                            let ir = match rng.below(4) {
                                0 => None,
                                1 => Some(Box::new(cantus_core::IrFile::new(""))),
                                n => Some(Box::new(cantus_core::IrFile::new(format!(
                                    "references/master {n}.flac"
                                )))),
                            };
                            return Command::SetEffectIr {
                                strip: host,
                                effect: e.id,
                                ir,
                                pedal: None,
                            };
                        }
                        // fx:lapsus — a slot of Lapsus's banks: a pattern of its own (out
                        // of range on purpose, so sanitizing is undone too), the factory's
                        // again, a slot past the bank, and onto kinds that have none.
                        if (e.spec.kind == EffectKind::TimeShaper && rng.below(3) == 0)
                            || rng.below(60) == 0
                        {
                            use cantus_core::fx::lapsus::{Lane, Pattern, Point};
                            let lane = if rng.below(2) == 0 {
                                Lane::Time
                            } else {
                                Lane::Vol
                            };
                            let pattern = (rng.below(4) != 0).then(|| {
                                Box::new(Pattern {
                                    len: rng.below(7) as u8,
                                    points: (0..rng.below(5))
                                        .map(|_| Point::new(rng.f32(-0.2, 1.2), rng.f32(-1.5, 1.5)))
                                        .collect(),
                                    name: None,
                                })
                            });
                            return Command::SetLapsusPattern {
                                strip: host,
                                effect: e.id,
                                lane,
                                slot: rng.below(40) as u8,
                                pattern,
                                pedal: None, // fx3:contract
                            };
                        }
                        // fxa:contract — a lane of Fractus's: blocks out of order, overlapping,
                        // past the cycle and with wild amounts (so sanitizing is undone too),
                        // an empty list clearing it, a lane past the ten, other kinds.
                        if (e.spec.kind == EffectKind::Glitch && rng.below(3) == 0)
                            || rng.below(60) == 0
                        {
                            use cantus_core::fx::fractus::Block;
                            let blocks = (0..rng.below(5))
                                .map(|_| Block {
                                    at: rng.below(300) as u16,
                                    len: rng.below(40) as u16,
                                    amount: rng.f32(-0.5, 1.5),
                                    prob: rng.f32(-0.5, 1.5),
                                })
                                .collect();
                            return Command::SetFractusLane {
                                strip: host,
                                effect: e.id,
                                lane: rng.below(12) as u8,
                                blocks,
                            };
                        }
                        // fxb:contract — Cedo's shape: points out of range and out of order
                        // (so sanitizing is undone too), the classic pump again, other kinds.
                        if (e.spec.kind == EffectKind::Ducker && rng.below(3) == 0)
                            || rng.below(60) == 0
                        {
                            use cantus_core::fx::cedo::Shape;
                            use cantus_core::fx::lapsus::Point;
                            let shape = (rng.below(4) != 0).then(|| {
                                Box::new(Shape {
                                    points: (0..rng.below(6))
                                        .map(|_| {
                                            Point::new(rng.f32(-0.2, 1.2), rng.f32(-0.5, 1.5))
                                                .bend(rng.f32(-1.5, 1.5))
                                        })
                                        .collect(),
                                })
                            });
                            return Command::SetCedoShape {
                                strip: host,
                                effect: e.id,
                                shape,
                                pedal: None, // fxb:cedo
                            };
                        }
                        // r51:faces — a Fluctus shape chosen from the library (ADR 0194): a
                        // factory shape, or wild points (out of range, too many) so making
                        // them safe is undone too; on other kinds as well.
                        if (e.spec.kind == EffectKind::VolumeShaper && rng.below(4) == 0)
                            || rng.below(80) == 0
                        {
                            use cantus_core::fx::fluctus_shapes::{shape_command, FACTORY};
                            let points: Vec<[f32; 4]> = if rng.below(3) == 0 {
                                (0..rng.below(20))
                                    .map(|_| {
                                        [
                                            rng.f32(-0.2, 1.2),
                                            rng.f32(-0.5, 1.5),
                                            rng.f32(-1.5, 1.5),
                                            rng.f32(-1.0, 7.0),
                                        ]
                                    })
                                    .collect()
                            } else {
                                FACTORY[rng.below(FACTORY.len() as u64) as usize]
                                    .points
                                    .to_vec()
                            };
                            return shape_command(host, e.id, &points);
                        }
                        if rng.below(3) == 0 {
                            return Command::SetEffectMix {
                                strip: host,
                                effect: e.id,
                                mix: rng.f32(-0.5, 1.5),
                            };
                        }
                        if e.spec.kind == EffectKind::External || rng.below(20) == 0 {
                            // A hosted plug-in's values by id — new, changed, forgotten —
                            // and whole states; on a native slot both are refused.
                            let id = rng.below(4) as u32;
                            if rng.below(4) == 0 {
                                let mut params = std::collections::BTreeMap::new();
                                params.insert(id, f64::from(rng.f32(-2.0, 2.0)));
                                return Command::SetPluginState {
                                    strip: host,
                                    effect: e.id,
                                    state: PluginState::new(vec![
                                        rng.below(256) as u8;
                                        rng.below(8) as usize
                                    ]),
                                    params,
                                };
                            }
                            return Command::SetPluginParam {
                                strip: host,
                                effect: e.id,
                                id,
                                value: (rng.below(5) != 0).then(|| f64::from(rng.f32(-2.0, 2.0))),
                            };
                        }
                        let infos = e.spec.kind.params();
                        let info = infos[rng.below(infos.len() as u64) as usize];
                        if rng.below(5) == 0 {
                            return Command::ClearEffectParam {
                                strip: host,
                                effect: e.id,
                                key: info.key.to_string(),
                            };
                        }
                        Command::SetEffectParam {
                            strip: host,
                            effect: e.id,
                            key: info.key.to_string(),
                            value: rng.f32(info.min - 1.0, info.max + 1.0),
                        }
                    }
                },
                None if on_master => Command::SetMasterFxEnabled {
                    enabled: rng.below(2) == 1,
                },
                // Strip controls and routing, including routes the command must refuse
                // (cycles, a strip feeding itself) and removals it must refuse (a strip
                // still fed): a refused command leaves nothing behind.
                None => match rng.below(20) {
                    // Docks and groups: a view of the desk, stored in the project, so as
                    // reversible as anything that renders — refused removals included.
                    15 => Command::SetStripDock {
                        id: st.id,
                        dock: Dock::ALL[rng.below(3) as usize],
                    },
                    16 => {
                        let color = Color::PALETTE[rng.below(8) as usize];
                        let g = project.make_strip_group("grp", color);
                        Command::InsertStripGroup {
                            index: rng.below(project.strip_groups.len() as u64 + 1) as usize,
                            group: Box::new(g),
                        }
                    }
                    17 => Command::SetStripGroup {
                        id: st.id,
                        group: project
                            .strip_groups
                            .get(rng.below(project.strip_groups.len() as u64 + 1) as usize)
                            .map(|g| g.id),
                    },
                    18 => match project
                        .strip_groups
                        .get(rng.below(project.strip_groups.len().max(1) as u64) as usize)
                    {
                        Some(g) => match rng.below(4) {
                            0 => Command::RemoveStripGroup { id: g.id },
                            1 => Command::SetStripGroupName {
                                id: g.id,
                                name: format!("G{}", rng.below(100)),
                            },
                            2 => Command::SetStripGroupColor {
                                id: g.id,
                                color: Color::PALETTE[rng.below(8) as usize],
                            },
                            _ => Command::SetStripGroupCollapsed {
                                id: g.id,
                                collapsed: rng.below(2) == 1,
                            },
                        },
                        None => Command::RemoveStripGroup { id: GroupId(9_999) },
                    },
                    19 => Command::SetStripDock {
                        id: st.id,
                        dock: Dock::Right,
                    },
                    8 => Command::SetStripSolo {
                        id: st.id,
                        soloed: rng.below(2) == 1,
                    },
                    9 => Command::SetStripSwapChannels {
                        id: st.id,
                        swap: rng.below(2) == 1,
                    },
                    10 => Command::SetStripFxEnabled {
                        id: st.id,
                        enabled: rng.below(2) == 1,
                    },
                    11 => Command::SetStripEq {
                        id: st.id,
                        band: rng.below(4) as u8,
                        field: [EqField::Freq, EqField::Gain, EqField::Q][rng.below(3) as usize],
                        value: rng.f32(-30.0, 30_000.0),
                    },
                    // Sends: new ones, changes to existing ones, ones that would loop, and
                    // ones to the strip itself — every refusal path as well as the work.
                    12 => Command::SetStripSend {
                        id: st.id,
                        send: Send {
                            to: project.strips[rng.below(strips as u64) as usize].id,
                            level: rng.f32(-0.2, 1.2),
                            enabled: rng.below(4) != 0,
                            tap: SendTap::ALL[rng.below(2) as usize],
                        },
                    },
                    // A send put back at a place in the list (the inverse of a removal),
                    // and ones that would loop or duplicate — every refusal path too.
                    13 if rng.below(2) == 0 => Command::InsertStripSend {
                        id: st.id,
                        index: rng.below(st.sends.len() as u64 + 2) as usize,
                        send: Send {
                            to: project.strips[rng.below(strips as u64) as usize].id,
                            level: rng.f32(-0.2, 1.2),
                            enabled: rng.below(4) != 0,
                            tap: SendTap::ALL[rng.below(2) as usize],
                        },
                    },
                    13 => Command::RemoveStripSend {
                        id: st.id,
                        to: st
                            .sends
                            .get(rng.below(st.sends.len().max(1) as u64) as usize)
                            .map(|s| s.to)
                            .unwrap_or(project.strips[rng.below(strips as u64) as usize].id),
                    },
                    14 => Command::MoveStrip {
                        id: st.id,
                        index: rng.below(strips as u64 + 1) as usize,
                    },
                    0 => Command::SetStripGain {
                        id: st.id,
                        gain_db: rng.f32(-96.0, 12.0),
                    },
                    1 => Command::SetStripPan {
                        id: st.id,
                        pan: rng.f32(-1.0, 1.0),
                    },
                    2 => Command::SetStripWidth {
                        id: st.id,
                        width: rng.f32(0.0, 2.0),
                    },
                    3 => Command::SetStripMute {
                        id: st.id,
                        muted: rng.below(2) == 1,
                    },
                    4 => Command::SetStripOutput {
                        id: st.id,
                        output: (rng.below(3) != 0)
                            .then(|| project.strips[rng.below(strips as u64) as usize].id),
                    },
                    5 if tracks > 0 => Command::SetTrackStrip {
                        id: project.tracks[rng.below(tracks as u64) as usize].id,
                        strip: (rng.below(4) != 0).then_some(st.id),
                    },
                    6 => {
                        let strip = project.make_strip("bus");
                        Command::InsertStrip {
                            index: rng.below(strips as u64 + 1) as usize,
                            strip: Box::new(strip),
                        }
                    }
                    _ => Command::RemoveStrip { id: st.id },
                },
            }
        }
        // Schema 4's clip fields: a clip is a window onto its content, and every one of
        // these has to be as reversible as the rest.
        15..=16 if tracks > 0 => {
            let ti = rng.below(tracks as u64) as usize;
            let t = &project.tracks[ti];
            let tid = t.id;
            let Some(c) = t.clips.get(rng.below(t.clips.len().max(1) as u64) as usize) else {
                return Command::SetTrackMute {
                    id: tid,
                    muted: rng.below(2) == 1,
                };
            };
            let cid = c.id;
            match rng.below(6) {
                0 => Command::SetClipOffset {
                    track: tid,
                    clip: cid,
                    offset: Ticks(rng.below(8000) as i64 - 4000),
                },
                1 => Command::SetClipLoop {
                    track: tid,
                    clip: cid,
                    content_length: (rng.below(2) == 1).then(|| Ticks(1 + rng.below(4000) as i64)),
                },
                2 => Command::SetClipMute {
                    track: tid,
                    clip: cid,
                    muted: rng.below(2) == 1,
                },
                3 => Command::SetClipColor {
                    track: tid,
                    clip: cid,
                    color: (rng.below(2) == 1).then(|| Color::PALETTE[rng.below(8) as usize]),
                },
                4 if tracks > 1 => Command::MoveClipToTrack {
                    from: tid,
                    to: project.tracks[rng.below(tracks as u64) as usize].id,
                    clip: cid,
                },
                _ => Command::SetClipBounds {
                    track: tid,
                    clip: cid,
                    start: Ticks(rng.below(20_000) as i64),
                    length: Ticks(1 + rng.below(8000) as i64),
                },
            }
        }
        // Pulsus: pad parameters and pad names. `SetInstrumentParam` is deliberately
        // aimed at *any* track, kit or not, so the "not applicable" path is exercised as
        // well as the working one — a command that fails must leave nothing behind.
        // r41:fides-input (ADR 0154): an instrument's sidechain has its own fuzz,
        // `fides_sidechain_undo_and_redo_among_the_others`, which draws these arms between
        // its own; 17 stays a rename here, so every other arm's draws keep their meaning
        // (drawn here, it moved seed 33 onto a take's frame after a tempo change — reported
        // in docs/round41/fides.md, *Fides's input as a sidechain*).
        18..=19 if tracks > 0 => {
            let ti = rng.below(tracks as u64) as usize;
            let id = project.tracks[ti].id;
            // Ids 1…9: a kit of two or seven pads has some of them and not others.
            let pad = PadId(1 + rng.below(9) as u16);
            let roll = rng.below(8);
            if roll == 0 {
                Command::SetPadName {
                    track: id,
                    pad,
                    name: format!("Pad{}", rng.below(100)),
                }
            } else if roll == 1 {
                // Pulsus II: a pad's layers replaced, emptied or re-zoned.
                let n = rng.below(4) as usize;
                let layers = (0..n)
                    .map(|i| {
                        let mut l = PadLayer::new(format!("l{i}.wav"));
                        l.vel_lo = 1 + rng.below(64) as u8;
                        l.xfade = rng.below(20) as u8;
                        l.tune = rng.f32(-12.0, 12.0);
                        l
                    })
                    .collect();
                Command::SetPadLayers {
                    track: id,
                    pad,
                    layers,
                }
            } else if roll == 2 {
                let field = KitField::ALL[rng.below(KitField::ALL.len() as u64) as usize];
                Command::SetInstrumentParam {
                    track: id,
                    param: InstrumentParam::PulsusKit(field),
                    value: rng.f32(-10.0, 70_000.0),
                }
            } else {
                let field = PadField::ALL[rng.below(PadField::ALL.len() as u64) as usize];
                Command::SetInstrumentParam {
                    track: id,
                    param: InstrumentParam::Pulsus { pad, field },
                    value: rng.f32(-100.0, 30_000.0),
                }
            }
        }
        // Instruments come and go, and pads come and go inside them. `RemovePad` on a
        // pitch that is not there and `InsertPad` on one that is both have to fail cleanly.
        20 if tracks > 0 => {
            let id = project.tracks[rng.below(tracks as u64) as usize].id;
            let spec = match rng.below(4) {
                0 => InstrumentSpec::Firmus(FirmusParams::default()),
                // A hosted instrument (ADR 0028), installed nowhere: the model only.
                3 => {
                    let mut plugin =
                        ExternalPlugin::new(PluginFormat::Clap, "org.example.synth", "Synth");
                    plugin.state = PluginState::new(vec![1, 2, rng.below(255) as u8]);
                    plugin.params.insert(0, -6.0);
                    InstrumentSpec::External(plugin)
                }
                1 => InstrumentSpec::Pulsus(PulsusParams::of(vec![
                    DrumPad::kick(),
                    DrumPad::snare(),
                ])),
                _ => {
                    let kinds = InstrumentKind::ALL;
                    let kind = kinds[rng.below(kinds.len() as u64) as usize];
                    InstrumentSpec::Native(NativeSpec::new(kind))
                }
            };
            Command::SetInstrument {
                track: id,
                spec: Box::new(spec),
            }
        }
        21 if tracks > 0 => {
            let id = project.tracks[rng.below(tracks as u64) as usize].id;
            let pitch = 35 + rng.below(6) as u8;
            if rng.below(2) == 0 {
                let mut pad = DrumPad::closed_hat();
                pad.pitch = pitch;
                Command::InsertPad {
                    track: id,
                    pad: Box::new(pad),
                }
            } else {
                let pad = PadId(1 + rng.below(9) as u16);
                Command::RemovePad { track: id, pad }
            }
        }
        // Native instruments (ADR 0023): numbers set and cleared, texts set and removed,
        // on any track — so the refused paths (not a native instrument, a key the kind
        // does not have) are walked as well as the working ones.
        22 if tracks > 0 => {
            let track = project.tracks[rng.below(tracks as u64) as usize].id;
            const NUMBERS: [&str; 6] =
                ["gain", "macro1", "macro8", "mod1.amt", "mod2.curve", "nope"];
            const TEXTS: [&str; 6] = [
                "mod1.src",
                "mod1.dst",
                "macro2.name",
                "sample",
                "mod9.via",
                "bad",
            ];
            match rng.below(3) {
                0 => Command::SetInstrumentValue {
                    track,
                    key: NUMBERS[rng.below(6) as usize].to_string(),
                    value: rng.f32(-60.0, 20.0),
                },
                1 => Command::ClearInstrumentValue {
                    track,
                    key: NUMBERS[rng.below(6) as usize].to_string(),
                },
                _ => Command::SetInstrumentText {
                    track,
                    key: TEXTS[rng.below(6) as usize].to_string(),
                    text: if rng.below(3) == 0 {
                        None
                    } else {
                        Some(format!("t{}", rng.below(10)))
                    },
                },
            }
        }
        // Recording (ADR 0025): arm, input, take lanes, the pool, a clip's lane — including
        // the refused paths (a lane on a clip that is not there, a trim that is not finite).
        23 if tracks > 0 => {
            let t = &project.tracks[rng.below(tracks as u64) as usize];
            let id = t.id;
            let clip =
                (!t.clips.is_empty()).then(|| t.clips[rng.below(t.clips.len() as u64) as usize].id);
            match rng.below(6) {
                0 => Command::SetTrackArmed {
                    id,
                    armed: rng.below(2) == 1,
                },
                1 => Command::SetTrackInput {
                    id,
                    input: match rng.below(4) {
                        0 => None,
                        1 => Some(TrackInput {
                            trim_db: f32::NAN,
                            ..TrackInput::mono(0)
                        }),
                        k => {
                            let mut i = if k == 2 {
                                TrackInput::mono(rng.below(4) as u16)
                            } else {
                                TrackInput::stereo(2 * rng.below(2) as u16)
                            };
                            i.monitor = [MonitorMode::Off, MonitorMode::Auto, MonitorMode::On]
                                [rng.below(3) as usize];
                            i.trim_db = rng.f32(-24.0, 24.0);
                            Some(i)
                        }
                    },
                },
                2 => Command::SetTrackTakesOpen {
                    id,
                    open: rng.below(2) == 1,
                },
                3 => Command::SetClipLane {
                    track: id,
                    clip: clip.unwrap_or(ClipId(9_999)),
                    lane: rng.below(4) as u8,
                },
                4 => {
                    let sid = AudioSourceId(project.alloc_id());
                    Command::InsertAudioSource {
                        source: AudioSource {
                            id: sid,
                            name: format!("take {}", sid.0),
                            path: format!("C:/rec/take {}.wav", sid.0),
                            sample_rate: 48_000,
                            channels: 1 + rng.below(2) as u8,
                            frames: rng.below(1_000_000),
                            sha256: None,
                            recorded: true,
                        },
                    }
                }
                _ => {
                    // An audio clip on a take lane, over a source in the pool (or a refused
                    // one over a source that is not).
                    let source = project
                        .audio_pool
                        .first()
                        .map(|s| s.id)
                        .unwrap_or(AudioSourceId(9_998));
                    let mut c = project.make_audio_clip(
                        "take",
                        source,
                        Ticks::beats(rng.below(16) as i64),
                        Ticks::beats(1 + rng.below(4) as i64),
                    );
                    c.lane = rng.below(3) as u8;
                    // A fine offset under the tick, as a recorded take has (round 19).
                    if let Some(a) = c.audio.as_mut() {
                        a.slip_frames = rng.below(25) as i32 - 12;
                    }
                    Command::InsertClip {
                        track: id,
                        clip: Box::new(c),
                    }
                }
            }
        }
        24 => {
            let mut settings = project.recording.clone();
            match rng.below(5) {
                0 => settings.count_in_bars = [0, 1, 2, 4][rng.below(4) as usize],
                1 => {
                    let a = Ticks::beats(rng.below(16) as i64);
                    settings.punch = Some(LoopRegion {
                        start: a,
                        end: a + Ticks::beats(1 + rng.below(8) as i64),
                    });
                    settings.punch_enabled = rng.below(2) == 1;
                }
                2 => {
                    settings.take_mode = [TakeMode::Stack, TakeMode::Replace, TakeMode::Overdub]
                        [rng.below(3) as usize];
                    settings.loop_takes = rng.below(2) == 1;
                }
                3 => {
                    settings.click = [
                        ClickMode::Always,
                        ClickMode::Recording,
                        ClickMode::CountInOnly,
                    ][rng.below(3) as usize];
                    settings.click_db = rng.f32(-24.0, 6.0);
                    // Round 28 (schema 26): the click's voice and its accent, from the
                    // draws already made (a new draw would move the fixed seeds' cases).
                    let d = settings.click_db;
                    settings.click_sound = cantus_core::ClickSound::ALL[(d.abs() as usize) % 3];
                    settings.click_accent = d > -9.0;
                }
                _ => settings.click_db = f32::INFINITY,
            }
            Command::SetRecordSettings { settings }
        }
        // Automation clips (ADR 0027): made for every kind of target, a vanished one
        // included; curves replaced, broken (refused), cleared; lanes shown and hidden.
        25 if tracks > 0 => automation_command(rng, project),
        // Hosted instruments (ADR 0028): a value set and forgotten, a whole state, on any
        // track — the refused paths (not a hosted instrument, a value that is not finite)
        // are walked as well as the working ones.
        26 if tracks > 0 => {
            let track = project.tracks[rng.below(tracks as u64) as usize].id;
            match rng.below(4) {
                0 => Command::SetInstrumentPluginParam {
                    track,
                    id: rng.below(4) as u32,
                    value: Some(rng.f32(-60.0, 12.0) as f64),
                },
                1 => Command::SetInstrumentPluginParam {
                    track,
                    id: rng.below(4) as u32,
                    value: None,
                },
                2 => Command::SetInstrumentPluginParam {
                    track,
                    id: 0,
                    value: Some(f64::NAN),
                },
                _ => {
                    let mut params = std::collections::BTreeMap::new();
                    params.insert(rng.below(4) as u32, rng.f32(0.0, 1.0) as f64);
                    Command::SetInstrumentPluginState {
                        track,
                        state: PluginState::new(vec![rng.below(255) as u8; 3]),
                        params,
                    }
                }
            }
        }
        // The clipboard (ADR 0036): a paste of clips copied from anywhere (automation
        // clips and a foreign audio file included), a cut of clips or of notes, a paste of
        // notes that may grow its clip — each one Batch, one undo step.
        27 if tracks > 0 => clipboard_paste_clips(rng, project),
        28 if tracks > 0 => clipboard_cut(rng, project),
        29 if tracks > 0 => clipboard_paste_notes(rng, project),
        // A cut of a time range across every track (cmd.cut_time).
        30 if tracks > 0 => clipboard_cut_time(rng, project),
        // Linked clips (ADR 0037): linked copies (the duplicate, the Alt-drag, a linked
        // paste), Make unique, Link to, and edits made through one sibling — notes, name,
        // colour, audio settings, a curve, the whole content — which must reach them all.
        31 | 32 if tracks > 0 => linked_copies(rng, project),
        33 if tracks > 0 => make_unique(rng, project),
        34 if tracks > 0 => link_to(rng, project),
        35 if tracks > 0 => edit_through_sibling(rng, project),
        // A whole track brought in with a link group of its own clips (an MCP call), one
        // time in three with the two members disagreeing (refused).
        36 => linked_track(rng, project),
        // Round 25 (ADR 0041): every routing batch the interface issues — sends, outputs
        // and keys made, moved, removed and converted, a new return, tracks routed, a tap
        // switched — and strips and groups moved along the desk.
        37 | 38 => routing_batch(rng, project),
        39 => order_batch(rng, project),
        // Round 28 (ADR 0054): the pitch editor's edits on an audio clip — notes stored,
        // moved, split, joined, stretched, corrected, the key, A/B, cleared — and the
        // refused ones (an edit that is not valid, a clip that is not audio).
        40 if tracks > 0 => pitch_command(rng, project),
        // Round 28 (ADR 0057): modulators made, removed and edited on tracks, strips and
        // the master — sources, routes, depths, nesting — and the refused ones.
        41 => modulator_command(rng, project),
        // Round 28 (ADR 0058): comp seams moved as a unit (and refused where there is no
        // seam), seam crossfades set, alternate comps kept with their windows; schema 32:
        // a clip made a comp window and not (refused for a clip that is not there), a comp
        // window split (both halves stay the comp's), copied and pasted (never one).
        42 if tracks > 0 => comp_command(rng, project),
        // Round 29 (contract): one arm reserved per builder, each a helper in its own
        // section at the end of this file — tempo (ADR 0060), warp (0061), controllers
        // (0062), isolation (0063), freeze (0064). Until a builder fills its helper it
        // falls through to a project rename, so the draws of every other arm keep their
        // meaning.
        43 => round29_tempo_command(rng, project),
        44 if tracks > 0 => round29_warp_command(rng, project),
        45 => round29_controller_command(rng, project),
        46 => round29_hosting_command(rng, project),
        47 if tracks > 0 => round29_freeze_command(rng, project),
        // Round 31 (ADR 0069): note-effect chains and their parameters, the key, clip
        // grooves and the pool, a commit and a bake — and the refused ones.
        48 => round31_midi_command(rng, project),
        // r42 fix2-model (review 8): the tunings and the notes' articulation in the mix.
        49 => tuning_command(rng, project),
        _ => Command::SetProjectName {
            name: format!("P{}", rng.below(100)),
        },
    }
}

/// 1 to 3 random clips from any tracks.
fn random_clip_refs(rng: &mut Lcg, project: &Project) -> Vec<(TrackId, ClipId)> {
    let all: Vec<(TrackId, ClipId)> = project
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter().map(move |c| (t.id, c.id)))
        .collect();
    if all.is_empty() {
        return Vec::new();
    }
    (0..1 + rng.below(3))
        .map(|_| all[rng.below(all.len() as u64) as usize])
        .collect()
}

fn clipboard_paste_clips(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::clipboard::{self, ClipOrigin, ClipRow, Clipboard, Payload, SourcePlan};
    let sel = random_clip_refs(rng, project);
    let mut board = Clipboard::new(
        ClipOrigin::default(),
        project,
        clipboard::copy_clips(project, &sel),
    );
    let mut plans = std::collections::HashMap::new();
    // One in four: an audio clip from another project, whose file is added with it.
    if rng.below(4) == 0 {
        let foreign = AudioSourceId(9_000_000 + rng.below(1000));
        let mut clip = project.make_clip("far", Ticks::ZERO, Ticks::beats(1 + rng.below(4) as i64));
        clip.audio = Some(AudioRegion::of(foreign));
        if let Payload::Clips { rows, .. } = &mut board.payload {
            rows.push(ClipRow {
                row: rng.below(3) as usize,
                track: TrackId(1),
                clip,
            });
        }
        let source = AudioSource {
            id: AudioSourceId(project.alloc_id()),
            name: "far".into(),
            path: "D:/elsewhere/far.wav".into(),
            sample_rate: 44_100,
            channels: 1,
            frames: 44_100,
            sha256: None,
            recorded: false,
        };
        plans.insert(foreign, SourcePlan::Insert(source));
    }
    // A foreign payload might carry the project's own source ids: keep them only from
    // the same origin.
    let same_origin = rng.below(3) != 0;
    if same_origin {
        for s in &project.audio_pool {
            plans.entry(s.id).or_insert(SourcePlan::Reuse(s.id));
        }
    }
    let row = rng.below(project.tracks.len() as u64 + 1) as usize;
    let at = Ticks::beats(rng.below(64) as i64);
    let mut next = project.next_id;
    let mut ids = || {
        let id = next;
        next += 1;
        id
    };
    let linked = rng.below(2) == 0;
    let out = clipboard::paste_clips(
        project,
        &board,
        same_origin,
        row,
        at,
        &plans,
        linked,
        &mut ids,
    );
    project.next_id = next;
    Command::Batch {
        label_key: "cmd.paste_clips".into(),
        commands: out.commands,
    }
}

fn clipboard_cut(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::clipboard;
    let with_notes: Vec<(TrackId, ClipId, Vec<NoteId>)> = project
        .tracks
        .iter()
        .flat_map(|t| {
            t.clips
                .iter()
                .filter(|c| !c.notes.is_empty())
                .map(move |c| (t.id, c.id, c.notes.iter().map(|n| n.id).collect()))
        })
        .collect();
    if rng.below(2) == 0 && !with_notes.is_empty() {
        let (track, clip, notes) = &with_notes[rng.below(with_notes.len() as u64) as usize];
        let take = 1 + rng.below(notes.len() as u64) as usize;
        return Command::Batch {
            label_key: "cmd.cut_notes".into(),
            commands: vec![Command::RemoveNotes {
                track: *track,
                clip: *clip,
                ids: notes[..take].to_vec(),
            }],
        };
    }
    let sel = random_clip_refs(rng, project);
    Command::Batch {
        label_key: "cmd.cut_clips".into(),
        commands: clipboard::cut_clips(project, &sel),
    }
}

fn clipboard_paste_notes(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::clipboard;
    let notes: Vec<(TrackId, Clip)> = project
        .tracks
        .iter()
        .flat_map(|t| {
            t.clips
                .iter()
                .filter(|c| c.audio.is_none() && c.automation.is_none())
                .map(move |c| (t.id, c.clone()))
        })
        .collect();
    if notes.is_empty() {
        return Command::SetProjectName {
            name: format!("P{}", rng.below(100)),
        };
    }
    // Half the time a linked clip, so a paste that grows it grows its siblings too.
    let linked: Vec<&(TrackId, Clip)> = notes.iter().filter(|(_, c)| c.link.is_some()).collect();
    let (track, clip) = if !linked.is_empty() && rng.below(2) == 0 {
        linked[rng.below(linked.len() as u64) as usize]
    } else {
        &notes[rng.below(notes.len() as u64) as usize]
    };
    let mut board: Vec<Note> = (0..1 + rng.below(4))
        .map(|i| Note {
            id: NoteId(0),
            start: Ticks::beats(i as i64),
            length: Ticks::QUARTER,
            pitch: 40 + rng.below(40) as u8,
            velocity: 1 + rng.below(127) as u8,
            muted: rng.below(5) == 0,
            release: 0,
            expr: None, // r33:mpe,
            tech: None,
            step: None, // r48:motor
        })
        .collect();
    // Release velocities (ADR 0068), from what was drawn: the main stream is as it was.
    for n in &mut board {
        n.release = (n.pitch.wrapping_mul(3).wrapping_add(n.velocity)) % 128;
    }
    // Sometimes well past the end, so the clip has to grow (or its loop lengthen).
    let at = clip.offset + Ticks::beats(rng.below(24) as i64);
    let mut next = project.next_id;
    let (mut commands, _) = clipboard::paste_notes(*track, clip, &board, at, &mut || {
        let id = next;
        next += 1;
        id
    });
    project.next_id = next;
    // As the piano roll does: the copies that showed what it showed grow with it.
    commands.extend(links::follow_window(project, (*track, clip.id), &commands));
    Command::Batch {
        label_key: "cmd.paste".into(),
        commands,
    }
}

/// A cut of a random `[from, to)` across every track, as the arrangement's Cut of a time
/// selection runs it. Two times in three the batch first lays a clip under the range that
/// the crop treats specially — a looping note clip, a looping automation clip, a reversed
/// audio clip with fades — so those paths run on every seed, whatever else is there.
fn clipboard_cut_time(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::clipboard;
    let from = Ticks(rng.below(Ticks::beats(24).0 as u64) as i64);
    let to = from + Ticks(1 + rng.below(Ticks::beats(12).0 as u64) as i64);
    let tid = project.tracks[rng.below(project.tracks.len() as u64) as usize].id;
    let start = Ticks(from.0 - rng.below(Ticks::beats(6).0 as u64) as i64).max(Ticks::ZERO);
    let length = Ticks::beats(1 + rng.below(16) as i64);
    let period = Some(Ticks(1 + rng.below(Ticks::beats(5).0 as u64) as i64));
    let mut prelude = Vec::new();
    match rng.below(6) {
        0 | 1 => {
            let mut c = project.make_clip("loop", start, length);
            c.content_length = period;
            for _ in 0..1 + rng.below(5) {
                let at = Ticks(rng.below(Ticks::beats(6).0 as u64) as i64);
                c.notes
                    .push(project.make_note(at, Ticks::QUARTER, 40 + rng.below(40) as u8, 90));
            }
            // Notes are kept sorted, as every editor leaves them.
            c.notes.sort_by_key(|n| (n.start, n.pitch));
            prelude.push(Command::InsertClip {
                track: tid,
                clip: Box::new(c),
            });
        }
        2 | 3 => {
            let mut pts = random_points(rng);
            pts.push(AutoPoint::new(Ticks::ZERO, rng.f32(0.0, 1.0)));
            pts.sort_by_key(|p| p.tick);
            let target = AutoTarget::TrackGain(tid);
            let mut c = project.make_automation_clip("auto", target, start, length, pts);
            c.content_length = period;
            prelude.push(Command::InsertClip {
                track: tid,
                clip: Box::new(c),
            });
        }
        4 => {
            let source = match project.audio_pool.first() {
                Some(s) => s.id,
                None => {
                    let s = AudioSource {
                        id: AudioSourceId(project.alloc_id()),
                        name: "cut".into(),
                        path: "C:/nowhere/cut.wav".into(),
                        sample_rate: 48_000,
                        channels: 1,
                        frames: 48_000 * 60,
                        sha256: None,
                        recorded: false,
                    };
                    let id = s.id;
                    prelude.push(Command::InsertAudioSource { source: s });
                    id
                }
            };
            let mut c = project.make_audio_clip("rev", source, start, length);
            let a = c.audio.as_mut().unwrap();
            a.reverse = rng.below(2) == 0;
            a.fade_in = Ticks(rng.below(length.0 as u64) as i64);
            a.fade_out = Ticks(rng.below(length.0 as u64) as i64);
            prelude.push(Command::InsertClip {
                track: tid,
                clip: Box::new(c),
            });
        }
        _ => {}
    }
    // The crop is planned on the project as the prelude leaves it.
    let mut scratch = CommandBus::new(project.clone());
    if !prelude.is_empty()
        && scratch
            .execute(
                Command::Batch {
                    label_key: String::new(),
                    commands: prelude.clone(),
                },
                Origin::System,
            )
            .is_err()
    {
        return Command::SetProjectName {
            name: format!("P{}", rng.below(100)),
        };
    }
    let mut next = project.next_id;
    let crops = clipboard::time_crops(scratch.project(), from, to, &mut || {
        let id = next;
        next += 1;
        id
    });
    project.next_id = next;
    prelude.extend(crops.into_iter().flat_map(|c| c.cut));
    Command::Batch {
        label_key: "cmd.cut_time".into(),
        commands: prelude,
    }
}

/// A track whose two clips name one new link group; one time in three their notes differ
/// and `InsertTrack` must refuse it.
fn linked_track(rng: &mut Lcg, project: &mut Project) -> Command {
    let mut t = project.make_track(format!("L{}", rng.below(100)));
    let link = Some(LinkId(project.alloc_id()));
    let mut a = project.make_clip("la", Ticks::ZERO, Ticks::beats(4));
    a.notes.push(project.make_note(
        Ticks(rng.below(3000) as i64),
        Ticks::QUARTER,
        rng.below(128) as u8,
        1 + rng.below(127) as u8,
    ));
    a.link = link;
    let mut b = Clip {
        id: ClipId(project.alloc_id()),
        start: Ticks::beats(8),
        ..a.clone()
    };
    if rng.below(3) == 0 {
        b.notes[0].pitch = (b.notes[0].pitch + 1) % 128;
    }
    t.clips = vec![a, b];
    Command::Batch {
        label_key: "fuzz.linked_track".into(),
        commands: vec![Command::InsertTrack {
            index: rng.below(project.tracks.len() as u64 + 1) as usize,
            track: Box::new(t),
        }],
    }
}

/// The kinds the fuzz knew before round 28: the generator draws among these, so every arm
/// draws the same numbers as before (the coverage check counts on the seeds).
const KINDS_BEFORE_ROUND_28: usize = 12;

/// An effect kind for an insert or a swap: one of the older kinds by the generator, and
/// where it names the delay or the reverb (which take neither a key nor notes), every
/// other time a kind of round 28's, chosen by the next id rather than the generator.
fn fuzz_kind(rng: &mut Lcg, project: &Project) -> EffectKind {
    let kind = EffectKind::ALL[rng.below(KINDS_BEFORE_ROUND_28 as u64) as usize];
    if matches!(kind, EffectKind::Delay | EffectKind::Reverb) && project.next_id.is_multiple_of(2) {
        let new = &EffectKind::ALL[KINDS_BEFORE_ROUND_28..];
        new[(project.next_id / 2) as usize % new.len()]
    } else {
        kind
    }
}

fn strip_at(rng: &mut Lcg, project: &Project) -> StripId {
    project.strips[rng.below(project.strips.len() as u64) as usize].id
}

/// 1 to 3 strips, now and then the master or a stale id among them (refused or skipped).
fn some_strips(rng: &mut Lcg, project: &Project) -> Vec<StripId> {
    (0..1 + rng.below(3))
        .map(|_| match rng.below(12) {
            0 => StripId::MASTER,
            1 => StripId(77_777),
            _ => strip_at(rng, project),
        })
        .collect()
}

/// A routing batch built by `routing::plan` from random strips and routes — what the
/// cables, the matrix, the menus and the route-here plate issue. When the plan says there
/// is nothing to do, a bare send is tried instead (applied or refused).
fn routing_batch(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::routing::{self, plan, End, Route};
    let a = strip_at(rng, project);
    let b = strip_at(rng, project);
    let edges = routing::edges(project);
    let route = edges
        .get(rng.below(edges.len() as u64) as usize)
        .map(|e| match e.kind {
            routing::EdgeKind::Output => Route::output(e.from, e.to),
            routing::EdgeKind::Send { .. } => Route::send(e.from, e.to),
            routing::EdgeKind::Key { effect } => Route::key(e.from, e.to, effect),
            routing::EdgeKind::TrackKey { track } => Route::track_key(project, e.from, track),
        });
    let cmd = match rng.below(12) {
        0 => {
            let sources = some_strips(rng, project);
            plan::add_sends(project, &sources, b)
        }
        1 => {
            let sources = some_strips(rng, project);
            let to = if rng.below(4) == 0 {
                StripId::MASTER
            } else {
                b
            };
            plan::replace_outputs(project, &sources, to)
        }
        2 => {
            let host = if rng.below(5) == 0 {
                StripId::MASTER
            } else {
                b
            };
            let chain = project.effects_of(host).cloned().unwrap_or_default();
            chain
                .get(rng.below(chain.len().max(1) as u64) as usize)
                .and_then(|e| plan::key(project, a, host, e.id))
        }
        3 => {
            let kind = [EffectKind::Compressor, EffectKind::Gate, EffectKind::Delay]
                [rng.below(3) as usize];
            let slot = project.make_effect(kind);
            let label = if kind == EffectKind::Gate {
                "cmd.gate_key"
            } else {
                "cmd.comp_duck"
            };
            plan::key_with(project, a, b, slot, label)
        }
        4 => route.and_then(|r| {
            let end = if rng.below(2) == 0 {
                End::Source
            } else {
                End::Destination
            };
            let to = if rng.below(6) == 0 {
                StripId::MASTER
            } else {
                b
            };
            plan::move_route(project, r, end, to)
        }),
        5 => route.and_then(|r| plan::remove_route(project, r)),
        6 => {
            // A strip with a send, when there is one; else `a` sends to `b` first, in the
            // same batch (r37:drums: the strips that had sends now go with their kits).
            let sending: Vec<StripId> = project
                .strips
                .iter()
                .filter(|s| !s.sends.is_empty())
                .map(|s| s.id)
                .collect();
            match sending
                .get(rng.below(sending.len().max(1) as u64) as usize)
                .copied()
            {
                Some(from) => {
                    let to = project
                        .strip(from)
                        .and_then(|s| s.sends.first())
                        .map(|x| x.to);
                    to.and_then(|to| plan::send_to_output(project, from, to))
                }
                None => {
                    let mut q = project.clone();
                    let first = Command::SetStripSend {
                        id: a,
                        send: Send::new(b),
                    };
                    first.clone().apply(&mut q).ok().and_then(|_| {
                        plan::send_to_output(&q, a, b).map(|then| Command::Batch {
                            label_key: "cmd.send_to_output".into(),
                            commands: vec![first, then],
                        })
                    })
                }
            }
        }
        7 => {
            // A strip routed somewhere other than the master, when there is one.
            let routed: Vec<StripId> = project
                .strips
                .iter()
                .filter(|s| s.output.is_some())
                .map(|s| s.id)
                .collect();
            match routed
                .get(rng.below(routed.len().max(1) as u64) as usize)
                .copied()
            {
                Some(from) => plan::output_to_send(project, from),
                // None routed yet (a kit's pad strips, once routed strips, now go with
                // their kit — r37:drums): `a` into `b` first, in the same batch.
                None => {
                    let mut q = project.clone();
                    let first = Command::SetStripOutput {
                        id: a,
                        output: Some(b),
                    };
                    first.clone().apply(&mut q).ok().and_then(|_| {
                        plan::output_to_send(&q, a).map(|then| Command::Batch {
                            label_key: "cmd.output_to_send".into(),
                            commands: vec![first, then],
                        })
                    })
                }
            }
        }
        8 => {
            let ret = project.make_strip("Return");
            let effect = match rng.below(3) {
                0 => None,
                1 => Some(project.make_effect(EffectKind::Space)),
                _ => Some(project.make_effect(EffectKind::Delay)),
            };
            let sources = some_strips(rng, project);
            plan::new_return(project, &sources, ret, effect)
        }
        9 if !project.tracks.is_empty() => {
            let n = project.tracks.len() as u64;
            let tracks: Vec<TrackId> = (0..1 + rng.below(2))
                .map(|_| project.tracks[rng.below(n) as usize].id)
                .collect();
            let to = (rng.below(4) != 0).then_some(b);
            plan::route_tracks(project, &tracks, to)
        }
        // ADR 0147: the selection (strips, tracks, or both) to a new bus.
        10 => {
            let strips = some_strips(rng, project);
            let tracks: Vec<TrackId> = if project.tracks.is_empty() || rng.below(2) == 0 {
                Vec::new()
            } else {
                let n = project.tracks.len() as u64;
                (0..1 + rng.below(3))
                    .map(|_| project.tracks[rng.below(n) as usize].id)
                    .collect()
            };
            let bus = project.make_strip("Bus 1");
            // ADR 0147 §5: the tracks reaching it folded too, most of the time.
            let folder = (rng.below(4) != 0).then(|| cantus_core::TrackFolder {
                id: cantus_core::FolderId(project.alloc_id()),
                name: "Bus 1".into(),
                color: Color::PALETTE[0],
                open: true,
            });
            plan::new_bus(project, &strips, &tracks, bus, folder)
        }
        _ => {
            let to = project.strip(a).and_then(|s| s.sends.last()).map(|x| x.to);
            let tap = SendTap::ALL[rng.below(2) as usize];
            to.and_then(|to| plan::set_send_tap(project, a, to, tap))
        }
    };
    cmd.unwrap_or(Command::SetStripSend {
        id: a,
        send: Send::new(b),
    })
}

/// Strips and groups moved along the desk by `routing::order`: drags of a strip or a
/// selection to a spot in any dock, a group dragged by its separator, Alt+←/→.
fn order_batch(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::routing::order::{self, Spot};
    let dock = [Dock::Left, Dock::Middle, Dock::Right][rng.below(3) as usize];
    let in_dock: Vec<StripId> = project
        .strips
        .iter()
        .filter(|s| s.dock == dock)
        .map(|s| s.id)
        .collect();
    let spot = match in_dock.get(rng.below(in_dock.len() as u64 + 1) as usize) {
        Some(id) => Spot::before(dock, *id),
        None => Spot::end(dock),
    };
    // A group with members when there is one (an empty group moves nothing).
    let groups: Vec<GroupId> = project
        .strip_groups
        .iter()
        .filter(|g| project.strips_in_group(g.id).next().is_some())
        .map(|g| g.id)
        .collect();
    if groups.is_empty() || rng.below(10) == 0 {
        // A group of 1 to 3 strips (the desk's *Create group*), so the group moves have
        // something to move.
        let g = project.make_strip_group("grp", Color::PALETTE[rng.below(8) as usize]);
        let id = g.id;
        let mut commands = vec![Command::InsertStripGroup {
            index: project.strip_groups.len(),
            group: Box::new(g),
        }];
        let start = rng.below(project.strips.len() as u64) as usize;
        for s in project
            .strips
            .iter()
            .skip(start)
            .take(1 + rng.below(3) as usize)
        {
            commands.push(Command::SetStripGroup {
                id: s.id,
                group: Some(id),
            });
        }
        return Command::Batch {
            label_key: "fuzz.group".into(),
            commands,
        };
    }
    let group = groups.get(rng.below(groups.len() as u64) as usize).copied();
    let delta = [-2, -1, 1, 2][rng.below(4) as usize];
    let cmd = match rng.below(6) {
        0 | 1 => {
            let sel = some_strips(rng, project);
            order::move_strips(project, &sel, spot)
        }
        2 | 5 => group.and_then(|g| order::move_group(project, g, spot)),
        3 => {
            let sel = match (rng.below(3), group) {
                (0, Some(g)) => project.strips_in_group(g).map(|s| s.id).collect(),
                _ => some_strips(rng, project),
            };
            order::nudge(project, &sel, delta)
        }
        _ => group.and_then(|g| order::nudge_group(project, g, delta)),
    };
    cmd.unwrap_or(Command::MoveStrip {
        id: strip_at(rng, project),
        index: rng.below(project.strips.len() as u64) as usize,
    })
}

/// Which routing batch a generated command is, for the coverage check (round 25).
fn routing_kind(cmd: &Command) -> Option<usize> {
    let Command::Batch { label_key, .. } = cmd else {
        return None;
    };
    [
        "cmd.add_send",
        "cmd.replace_output",
        "cmd.key_sidechain",
        "cmd.gate_key",
        "cmd.comp_duck",
        "cmd.move_route",
        "cmd.remove_route",
        "cmd.send_to_output",
        "cmd.output_to_send",
        "cmd.new_return",
        "cmd.route_tracks",
        "cmd.set_send_tap",
        "cmd.new_bus",
        "cmd.move_strips",
        "cmd.move_group",
    ]
    .iter()
    .position(|k| k == label_key)
}

/// Fresh ids from the project's counter, written back when the closure is done.
fn with_ids<R>(project: &mut Project, f: impl FnOnce(&Project, &mut dyn FnMut() -> u64) -> R) -> R {
    let mut next = project.next_id;
    let out = f(project, &mut || {
        let id = next;
        next += 1;
        id
    });
    project.next_id = next;
    out
}

/// Linked copies of 1 to 3 clips, on their own track or one below (the duplicate and the
/// Alt-drag with linking on). One time in eight, a clip that does not match the group it
/// names is slipped in, and the whole batch must be refused.
fn linked_copies(rng: &mut Lcg, project: &mut Project) -> Command {
    let sel = random_clip_refs(rng, project);
    let shift = Ticks::beats(1 + rng.below(16) as i64);
    let below = rng.below(2) == 1;
    let spoil = rng.below(8) == 0;
    let mut commands = with_ids(project, |p, ids| {
        let mut linker = links::Linker::new();
        let mut out = Vec::new();
        for (t, c) in &sel {
            let Some(index) = p.track_index(*t) else {
                continue;
            };
            let clip = p.tracks[index].clip(*c).expect("listed");
            let to = if below && clip.automation.is_none() {
                p.tracks[(index + 1).min(p.tracks.len() - 1)].id
            } else {
                *t
            };
            let (pre, copy) = linker.copy(*t, clip, clip.start + shift, ids);
            out.extend(pre);
            out.push(Command::InsertClip {
                track: to,
                clip: Box::new(copy),
            });
        }
        out
    });
    if spoil {
        if let Some(Command::InsertClip { clip, .. }) = commands.last_mut() {
            clip.name.push('!');
        }
    }
    Command::Batch {
        label_key: "cmd.duplicate_clips".into(),
        commands,
    }
}

fn make_unique(rng: &mut Lcg, project: &mut Project) -> Command {
    let linked: Vec<(TrackId, ClipId)> = project
        .tracks
        .iter()
        .flat_map(|t| {
            t.clips
                .iter()
                .filter(|c| c.link.is_some())
                .map(move |c| (t.id, c.id))
        })
        .collect();
    let sel = if linked.is_empty() || rng.below(4) == 0 {
        random_clip_refs(rng, project)
    } else {
        vec![linked[rng.below(linked.len() as u64) as usize]]
    };
    Command::Batch {
        label_key: "cmd.make_unique".into(),
        commands: links::make_unique(project, &sel),
    }
}

/// Link 1 to 3 clips to another: they take its content. One time in six a bare
/// `SetClipLink` into a group the clip does not match is tried instead (refused).
fn link_to(rng: &mut Lcg, project: &mut Project) -> Command {
    let sel = random_clip_refs(rng, project);
    let all = random_clip_refs(rng, project);
    let (Some(target), Some(first)) = (all.first().copied(), sel.first().copied()) else {
        return Command::SetProjectName {
            name: format!("P{}", rng.below(100)),
        };
    };
    if rng.below(6) == 0 {
        let link = project
            .track(target.0)
            .and_then(|t| t.clip(target.1))
            .and_then(|c| c.link)
            .unwrap_or(LinkId(project.next_id + 7));
        return Command::SetClipLink {
            track: first.0,
            clip: first.1,
            link: Some(link),
        };
    }
    // Half the time the target is one the *Link to…* picker offers (round 26): an entry of
    // `links::groups`, by its first member. Either way `would_link` — what the picker dims
    // a row by — must say beforehand exactly whether the batch links anything.
    let target = match links::groups(project) {
        // Chosen from the next id rather than the generator, so every other arm draws the
        // same numbers as before (the coverage check counts on the seeds).
        g if !g.is_empty() && project.next_id.is_multiple_of(2) => {
            g[(project.next_id / 2) as usize % g.len()].first
        }
        _ => target,
    };
    let commands = with_ids(project, |p, ids| links::link_to(p, &sel, target, ids));
    assert_eq!(
        links::would_link(project, &sel, target).is_ok(),
        !commands.is_empty(),
        "would_link disagrees with link_to: {sel:?} → {target:?}"
    );
    // And the picker's summary of the selection answers every entry as `would_link` does.
    let summary = links::Selection::of(project, &sel);
    for g in links::groups(project) {
        assert_eq!(
            summary.would_link(&g),
            links::would_link(project, &sel, g.first),
            "the selection summary disagrees: {sel:?} → {g:?}"
        );
    }
    Command::Batch {
        label_key: "cmd.link_clips".into(),
        commands,
    }
}

/// An edit through one member of a group of two or more.
fn edit_through_sibling(rng: &mut Lcg, project: &mut Project) -> Command {
    let sizes = links::sizes(project);
    let shared: Vec<(TrackId, Clip)> = project
        .tracks
        .iter()
        .flat_map(|t| {
            t.clips
                .iter()
                .filter(|c| c.link.is_some_and(|l| sizes[&l] > 1))
                .map(move |c| (t.id, c.clone()))
        })
        .collect();
    if shared.is_empty() {
        return linked_copies(rng, project);
    }
    let (track, c) = shared[rng.below(shared.len() as u64) as usize].clone();
    let clip = c.id;
    let cmd = match rng.below(7) {
        0 => Command::InsertNotes {
            track,
            clip,
            notes: vec![project.make_note(
                Ticks(rng.below(4000) as i64),
                Ticks(1 + rng.below(900) as i64),
                rng.below(128) as u8,
                1 + rng.below(127) as u8,
            )],
        },
        1 if !c.notes.is_empty() => Command::RemoveNotes {
            track,
            clip,
            ids: vec![c.notes[rng.below(c.notes.len() as u64) as usize].id],
        },
        2 if !c.notes.is_empty() => {
            let mut n = c.notes[rng.below(c.notes.len() as u64) as usize].clone();
            n.start = Ticks(rng.below(4000) as i64);
            n.velocity = 1 + rng.below(127) as u8;
            Command::SetNotes {
                track,
                clip,
                notes: vec![n],
            }
        }
        3 => Command::SetClipColor {
            track,
            clip,
            color: Some(Color::PALETTE[rng.below(Color::PALETTE.len() as u64) as usize]),
        },
        4 if c.audio.is_some() => {
            let mut a = c.audio.clone().unwrap();
            a.gain_db = rng.f32(-24.0, 6.0);
            a.fade_in = Ticks(rng.below(900) as i64);
            a.reverse = rng.below(2) == 0;
            Command::SetClipAudio {
                track,
                clip,
                audio: Some(a),
            }
        }
        4 if c.automation.is_some() => {
            let mut a = c.automation.clone().unwrap();
            a.points = random_points(rng);
            Command::SetClipAutomation {
                track,
                clip,
                automation: Some(a),
            }
        }
        5 => {
            let mut content = links::ClipContent::of(&c);
            content.name = format!("n{}", rng.below(100));
            if c.audio.is_none() && c.automation.is_none() {
                content.notes = vec![project.make_note(
                    Ticks(rng.below(2000) as i64),
                    Ticks::QUARTER,
                    rng.below(128) as u8,
                    90,
                )];
            }
            Command::SetClipContent {
                track,
                clip,
                content: Box::new(content),
            }
        }
        _ => Command::SetClipName {
            track,
            clip,
            name: format!("s{}", rng.below(100)),
        },
    };
    Command::Batch {
        label_key: "fuzz.sibling_edit".into(),
        commands: vec![cmd],
    }
}

fn random_points(rng: &mut Lcg) -> Vec<AutoPoint> {
    let mut pts: Vec<AutoPoint> = (0..rng.below(6))
        .map(|_| AutoPoint {
            tick: Ticks(rng.below(4000) as i64),
            value: rng.f32(0.0, 1.0),
            tension: rng.f32(-1.0, 1.0),
            shape: Shape::ALL[rng.below(Shape::ALL.len() as u64) as usize],
        })
        .collect();
    pts.sort_by_key(|p| p.tick);
    pts
}

fn automation_command(rng: &mut Lcg, project: &mut Project) -> Command {
    let tracks = project.tracks.len() as u64;
    let t = &project.tracks[rng.below(tracks) as usize];
    let tid = t.id;
    let autos: Vec<ClipId> = t
        .clips
        .iter()
        .filter(|c| c.automation.is_some())
        .map(|c| c.id)
        .collect();
    match rng.below(4) {
        0 | 1 if !autos.is_empty() => {
            let clip = autos[rng.below(autos.len() as u64) as usize];
            let mut auto = project
                .track(tid)
                .and_then(|t| t.clip(clip))
                .and_then(|c| c.automation.clone())
                .unwrap();
            match rng.below(4) {
                0 => auto.points = random_points(rng),
                // Out of range and out of order: refused, and nothing changes.
                1 => {
                    auto.points = vec![AutoPoint::new(Ticks(9), 3.0), AutoPoint::new(Ticks(1), 0.5)]
                }
                2 => auto.target = AutoTarget::TrackPan(tid),
                _ => {
                    return Command::SetClipAutomation {
                        track: tid,
                        clip,
                        automation: None,
                    }
                }
            }
            Command::SetClipAutomation {
                track: tid,
                clip,
                automation: Some(auto),
            }
        }
        2 => {
            let open = rng.below(2) == 1;
            // Round 31 (ADR 0068): two times in three a note clip's controller lanes or an
            // automation mode instead — drawn from a side stream, so the main one (and so
            // every other arm's draws) is what it was.
            let mut side = Lcg(rng.0 ^ 0x5DEE_CE66_D1CE_4E5B);
            match side.below(3) {
                0 => Command::SetTrackAutomationOpen { id: tid, open },
                1 => lanes_command(&mut side, project, tid),
                _ => auto_mode_command(&mut side, project, tid),
            }
        }
        _ => {
            let strip = project.strips[rng.below(project.strips.len() as u64) as usize].id;
            let effect = project.all_effects().next().map(|(_, e)| e.id);
            let target = match rng.below(7) {
                0 => AutoTarget::StripGain(strip),
                // A send's level (round 25: a moved send takes its clips along).
                6 => match project
                    .strips
                    .iter()
                    .find_map(|s| s.sends.first().map(|x| (s.id, x.to)))
                {
                    Some((strip, to)) => AutoTarget::Send { strip, to },
                    None => AutoTarget::StripPan(strip),
                },
                1 => AutoTarget::MasterWidth,
                2 => AutoTarget::TrackGain(tid),
                3 => match effect {
                    Some(effect) => AutoTarget::Effect {
                        effect,
                        key: "mix".into(),
                    },
                    None => AutoTarget::MasterPan,
                },
                4 => AutoTarget::Effect {
                    effect: EffectId(77_777),
                    key: "nothing".into(),
                },
                _ => AutoTarget::Firmus {
                    track: tid,
                    param: FirmusParam::Cutoff,
                },
            };
            let pts = random_points(rng);
            let clip = project.make_automation_clip(
                "auto",
                target,
                Ticks::beats(rng.below(32) as i64),
                Ticks::beats(1 + rng.below(8) as i64),
                pts,
            );
            Command::InsertClip {
                track: tid,
                clip: Box::new(clip),
            }
        }
    }
}

#[test]
fn undo_all_restores_initial_state_for_random_sequences() {
    let origins = [
        Origin::User,
        Origin::Script,
        Origin::Ai,
        Origin::Mcp,
        Origin::System,
    ];
    let mut exercised = [0usize; 14];
    let mut routed = [0usize; 15];
    // Pitch edits applied (ADR 0054): set, and cleared.
    let mut pitched = [0usize; 2];
    // Modulators (ADR 0057): inserted, removed, set; comping (ADR 0058): a seam moved, a
    // comps list keeping windows, a clip's comp flag set (schema 32), a comp window split
    // or copied.
    let mut modded = [0usize; 3];
    let mut comped = [0usize; 4];
    // Round 31 (ADR 0068): controller lanes set (some non-empty), a track's and the
    // master's automation mode.
    let mut laned = [0usize; 3];
    // Round 29, warp (ADR 0061): a warp set, cleared, and a marker edit applied.
    let mut warped = [0usize; 3];
    // The tempo track, metre and markers (ADR 0060): one count per command kind.
    let mut kept_frames = 0usize;
    let mut gestures = 0usize;
    let mut tempoed = [0usize; 13];
    // Round 29, isolation (ADR 0063): an insert's isolation set, an instrument's.
    let mut isolated = [0usize; 2];
    // Round 29, freeze (ADR 0064): a strip frozen, a track frozen, an unfreeze, and a
    // command some frozen target refused.
    let mut froze = [0usize; 4];
    // A track's kept delay set (or cleared) and refused (review 3).
    let mut delayed = [0usize; 2];
    // Round 29, controllers (ADR 0062): a mapping added, removed, replaced.
    let mut mappings = [0usize; 4];
    // Round 29's third review: the commands carrying an invalid warp in, each refused.
    let mut refused_warps = 0usize;
    // Round 31 (ADR 0069): per kind of `round31_kind`, applied and refused.
    let mut midi = [[0usize; 2]; 9];
    // Round 32 (ADR 0075): score settings applied and refused.
    let mut scored = [0usize; 2];
    // Round 33 (ADR 0076): per kind of `round33_session_command`, applied and refused.
    let mut sessioned = [[0usize; 2]; SESSION_KINDS];
    let mut mpe_done = [0usize; 2]; // r33:mpe
                                    // Round 33, launcher (ADR 0077): mappings of the session's targets, applied and refused.
    let mut launched = [0usize; 2];
    // r34:stems — round 34 (ADR 0085): provenance set, cleared, and gone with its source.
    let mut provenanced = [[0usize; 2]; 3]; // r34:stems
                                            // r36:mix - per kind of `round36_mix_command`, applied and refused.
    let mut mixed = [[0usize; 2]; MIX_KINDS]; // r36:mix
                                              // 120 sequences (round 31: one arm more spreads the draws thinner).
    let mut marked = [[0usize; 2]; 4]; // r36:editor
                                       // 120 sequences (round 31: one arm more spreads the draws thinner).
                                       // r36:ara — round 36 (ADR 0097): a clip bound to an ARA plug-in, let go, and refused.
    let mut ara_done = [[0usize; 2]; 5]; // r36:ara
                                         // r36:external - per kind of `round36_external_command`, applied and refused.
    let mut externaled = [[0usize; 2]; EXTERNAL_KINDS];
    // r37:drums - per kind of `round37_padout_command`, applied and refused.
    let mut padded = [[0usize; 2]; PADOUT_KINDS]; // r37:drums
                                                  // fx3:tabula - per kind of `fx3_board_command`, applied and refused.
    let mut boarded = [[0usize; 2]; BOARD_KINDS]; // fx3:tabula
    let mut controlled = [[0usize; 2]; FXD_KINDS]; // fxd:contract
                                                   // fxc:comparatio - Comparatio's reference lists, applied and refused.
    let mut referenced = [0usize; 2];
    // 120 sequences (round 31: one arm more spreads the draws thinner).
    for seed in fuzz_seeds(1..=120) {
        let mut rng = Lcg(seed);
        // The gestures' own draws, so the commands drawn stay the ones they were.
        let mut grng = Lcg(seed.wrapping_mul(0x9E37_79B9).wrapping_add(17));
        let mut bus = CommandBus::default();
        // Every other sequence with automatic crossfades on (ADR 0070): the step an edit
        // takes then holds the crossfades it made, undone and redone with it.
        if seed % 2 == 0 {
            bus.set_auto_crossfades(Some(cantus_core::crossfade::XfadeCurve::EqualPower));
        }
        let mut checkpoints: Vec<Project> = vec![bus.project().clone()];
        let mut applied = 0;
        let mut mixed_applied = 0; // r36:mix
                                   // Round 32 (ADR 0075): a track's score settings, drawn from a stream of their own
                                   // between the others — no generator reads them, so every other draw stays the one
                                   // it was — and refused when they are not valid or the track is not there.
        let mut srng = Lcg(seed.wrapping_mul(0x5851_F42D).wrapping_add(45));
        let mut qrng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(46));
        // r33:mpe — round 33 (ADR 0080): per-note expression and a hosted instrument's route,
        // from a stream of their own (every other draw stays the one it was).
        let mut mrng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(47)); // r33:mpe
        let mut lrng = Lcg(seed.wrapping_mul(0x1405_7B7D).wrapping_add(47));
        let mut prng = Lcg(seed.wrapping_mul(0x6C07_8965).wrapping_add(48)); // r34:stems
        let mut xrng = Lcg(seed.wrapping_mul(0x3C6E_F35F).wrapping_add(50)); // r36:mix
        let mut erng = Lcg(seed.wrapping_mul(0x9E37_79B9).wrapping_add(52)); // r36:editor
        let mut arng = Lcg(seed.wrapping_mul(0x9E37_79B1).wrapping_add(53)); // r36:ara
        let mut urng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(54)); // r36:external
        let mut krng = Lcg(seed.wrapping_mul(0x5851_F42D).wrapping_add(56)); // r37:drums
        let mut mkrng = Lcg(seed.wrapping_mul(0x2F6B_3A1D).wrapping_add(146)); // r46:clip-make
        let mut trng = Lcg(seed.wrapping_mul(0x9E37_79B9).wrapping_add(63)); // fx3:tabula
        let mut drng = Lcg(seed.wrapping_mul(0x5851_F42D).wrapping_add(67)); // fxd:contract
        let mut crng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(66)); // fxc:comparatio
        for _ in 0..120 {
            // r36:ara — a clip bound to an ARA plug-in or let go (ADR 0097), from `arng`.
            if arng.below(5) == 0 {
                let (k, cmd) = round36_ara_command(&mut arng, bus.project());
                let ok = side_execute(&mut bus, cmd, origins[arng.below(5) as usize], seed);
                ara_done[k][usize::from(!ok)] += 1;
                if ok {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // r33:mpe — an expression edit now and then, undone with the rest.
            if mrng.below(8) == 0 {
                let cmd = round33_mpe_command(&mut mrng, bus.project());
                let ok = side_execute(&mut bus, cmd, origins[mrng.below(5) as usize], seed);
                mpe_done[usize::from(!ok)] += 1;
                if ok {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            if srng.below(10) == 0 {
                let cmd = round32_score_command(&mut srng, &mut bus.project().clone());
                let ok = side_execute(&mut bus, cmd, origins[srng.below(5) as usize], seed);
                scored[usize::from(!ok)] += 1;
                if ok {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // Round 33 (ADR 0076): the session's commands and builders, from a stream of
            // their own (`qrng`), so every other draw stays the one it was.
            if qrng.below(3) == 0 {
                let mut scratch = bus.project().clone();
                let (k, cmd) = round33_session_command(&mut qrng, &mut scratch);
                let ok = side_execute(&mut bus, cmd, origins[qrng.below(5) as usize], seed);
                bus.reserve_ids(scratch.next_id);
                sessioned[k][usize::from(!ok)] += 1;
                if ok {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // Round 33, launcher (ADR 0077): a mapping of a slot, a scene, a stop button or
            // the global quantisation, from a stream of its own (`lrng`).
            if lrng.below(8) == 0 {
                let cmd = round33_launcher_command(&mut lrng, bus.project());
                let ok = side_execute(&mut bus, cmd, origins[lrng.below(5) as usize], seed);
                launched[usize::from(!ok)] += 1;
                if ok {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // r36:editor — a file's marks (ADR 0096 §6), from a stream of their own (`erng`).
            if erng.below(4) == 0 {
                let (k, cmd) = round36_marks_command(&mut erng, bus.project());
                let ok = side_execute(&mut bus, cmd, origins[erng.below(5) as usize], seed);
                marked[k][usize::from(!ok)] += 1;
                if ok {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // r34:stems — a file's provenance (ADR 0085), from a stream of its own (`prng`).
            if prng.below(4) == 0 {
                let (k, cmd) = round34_provenance_command(&mut prng, bus.project());
                let ok = side_execute(&mut bus, cmd, origins[prng.below(5) as usize], seed);
                provenanced[k][usize::from(!ok)] += 1;
                if ok {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // r36:mix - VCAs, snapshots, recalls and cues (ADR 0093), from a stream of their own.
            if xrng.below(6) == 0 {
                let mut scratch = bus.project().clone();
                let (k, cmd) = round36_mix_command(&mut xrng, &mut scratch);
                let ok = side_execute(&mut bus, cmd, origins[xrng.below(5) as usize], seed);
                bus.reserve_ids(scratch.next_id);
                mixed[k][usize::from(!ok)] += 1;
                if ok {
                    mixed_applied += 1; // r36:mix - its own count; `applied` is the main stream's
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // r46:clip-make — made clips (ADR 0180), from a stream of their own (`mkrng`):
            // the main stream's draws, and so its floor, stay as they were.
            if mkrng.below(12) == 0 {
                let mut scratch = bus.project().clone();
                let cmd = make_command(&mut mkrng, &mut scratch);
                bus.reserve_ids(scratch.next_id);
                if side_execute(&mut bus, cmd, Origin::User, seed) {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // r36:external - external units (ADR 0094), from a stream of their own (`urng`).
            if urng.below(5) == 0 {
                let mut scratch = bus.project().clone();
                let (k, cmd) = round36_external_command(&mut urng, &mut scratch);
                bus.reserve_ids(scratch.next_id);
                let ok = side_execute(&mut bus, cmd, origins[urng.below(5) as usize], seed);
                externaled[k][usize::from(!ok)] += 1;
                if ok {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // r37:drums - a kit split to strips and merged back, a pad's output (ADR 0100),
            // from a stream of their own (`krng`).
            // Sparse: a split adds a strip per pad, and the main stream draws among strips.
            if krng.below(10) == 0 {
                let mut scratch = bus.project().clone();
                let (k, cmd) = round37_padout_command(&mut krng, &mut scratch);
                bus.reserve_ids(scratch.next_id);
                let ok = side_execute(&mut bus, cmd, origins[krng.below(5) as usize], seed);
                padded[k][usize::from(!ok)] += 1;
                if ok {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // fxc:comparatio - Comparatio's references (ADR 0143), from a stream of their own
            // (`crng`): a Comparatio inserted where there is none, then its list of
            // references and the one compared set, grown, shrunk, cleared and refused.
            if crng.below(5) == 0 {
                let mut scratch = bus.project().clone();
                let (is_refs, cmd) = fxc_reference_command(&mut crng, &mut scratch);
                bus.reserve_ids(scratch.next_id);
                let ok = side_execute(&mut bus, cmd, origins[crng.below(5) as usize], seed);
                if is_refs {
                    referenced[usize::from(!ok)] += 1;
                }
                if ok {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // fx3:tabula - Tabula's boards (ADR 0131), from a stream of their own (`trng`).
            if trng.below(4) == 0 {
                let mut scratch = bus.project().clone();
                let (k, cmd) = fx3_board_command(&mut trng, &mut scratch);
                bus.reserve_ids(scratch.next_id);
                let ok = side_execute(&mut bus, cmd, origins[trng.below(5) as usize], seed);
                boarded[k][usize::from(!ok)] += 1;
                if ok {
                    let mut snap = bus.project().clone();
                    snap.next_id = 0;
                    checkpoints.push(snap);
                }
            }
            // fxd:contract - the X-Y pad and the formula controller (ADRs 0144, 0145), from a
            // stream of their own (`drng`).
            // (In a function of its own: the test's frame is already as large as a debug
            // build's stack allows.)
            if drng.below(4) == 0 {
                fxd_step(
                    &mut drng,
                    &mut bus,
                    &origins,
                    &mut controlled,
                    &mut checkpoints,
                    seed,
                );
            }
            // Id allocation mutates `next_id` outside the command system; keep the two in
            // sync by cloning the project only to *generate* the command, then re-applying
            // the allocation through a real project copy.
            let mut scratch = bus.project().clone();
            // r36:mix - the main stream draws among the audio strips: a VCA takes no output,
            // send, insert or track, and drawing it would only starve the main stream's count.
            // Without a VCA (every sequence before round 36) this changes no draw.
            scratch
                .strips
                .retain(|s| s.kind == cantus_core::vca::StripKind::Audio);
            let cmd = random_command(&mut rng, &mut scratch);
            // Keep the bus id counter in sync with the ids the generator handed out.
            while bus.project().next_id < scratch.next_id {
                bus.new_note(Ticks::ZERO, Ticks::QUARTER, 60, 100);
            }
            let origin = origins[rng.below(5) as usize];
            let invalid_warp = carries_invalid_warp(&cmd);
            let kind = clipboard_kind(&cmd);
            let route = routing_kind(&cmd);
            let pitch = match &cmd {
                Command::SetClipPitch { pitch, .. } => Some(usize::from(pitch.is_none())),
                _ => None,
            };
            let modulator = match &cmd {
                Command::InsertModulator { .. } => Some(0),
                Command::RemoveModulator { .. } => Some(1),
                Command::SetModulator { .. } => Some(2),
                _ => None,
            };
            let warp = match &cmd {
                Command::SetClipWarp { warp: None, .. } => Some(1),
                Command::SetClipWarp {
                    op: cantus_core::warp::WarpOp::AddMarker | cantus_core::warp::WarpOp::MoveMarker,
                    ..
                } => Some(2),
                Command::SetClipWarp { .. } => Some(0),
                _ => None,
            };
            let lanes = match &cmd {
                Command::SetClipLanes { lanes, .. } if !lanes.is_empty() => Some(0),
                Command::SetTrackAutoMode { .. } => Some(1),
                Command::SetMasterAutoMode { .. } => Some(2),
                _ => None,
            };
            let comp = match &cmd {
                Command::Batch { commands, .. }
                    if matches!(commands.last(), Some(Command::SetCompSeam { .. })) =>
                {
                    Some(0)
                }
                Command::SetTrackComps { comps, .. }
                    if comps.iter().any(|c| !c.windows.is_empty()) =>
                {
                    Some(1)
                }
                Command::SetClipComp { .. } => Some(2),
                Command::Batch { label_key, .. } if label_key == "cmd.comp_window_copies" => {
                    Some(3)
                }
                _ => None,
            };
            let mapped = match &cmd {
                Command::InsertMapping { .. } => Some(0),
                Command::RemoveMapping { .. } => Some(1),
                Command::SetMapping { .. } => Some(2),
                Command::SetModulatorAmount { .. } => Some(3),
                _ => None,
            };
            let isolation = match &cmd {
                Command::SetPluginIsolation { .. } => Some(0),
                Command::SetInstrumentIsolation { .. } => Some(1),
                _ => None,
            };
            // The clips a comp window's copies batch inserts, and whether each is the comp's:
            // the split's half (the first) is, the copies are not.
            let made: Vec<(TrackId, ClipId, bool)> = match &cmd {
                Command::Batch {
                    label_key,
                    commands,
                } if label_key == "cmd.comp_window_copies" => commands
                    .iter()
                    .filter_map(|c| match c {
                        Command::InsertClip { track, clip } => Some((*track, clip.id)),
                        _ => None,
                    })
                    .enumerate()
                    .map(|(i, (t, c))| (t, c, i == 0))
                    .collect(),
                _ => Vec::new(),
            };
            let tempo = tempo_kind(&cmd);
            let freezing = freeze_kind(&cmd);
            let delay = matches!(cmd, Command::SetTrackLateness { .. });
            let midi_k = round31_kind(&cmd);
            let shown: String = format!("{cmd:?}").chars().take(600).collect();
            // Reviews 3-4: a tempo edit keeps every take where it comes in, its windows on
            // one line, the windows that shared an origin sharing it still.
            let tempo_cmd = cantus_core::tempo::keep::changes_tempo(&cmd);
            let starts = tempo_cmd.then(|| windows_of(bus.project()));
            let plain = matches!(
                cmd,
                Command::SetTempo { .. }
                    | Command::SetTempoTrack { .. }
                    | Command::InsertTempoPoint { .. }
                    | Command::RemoveTempoPoint { .. }
                    | Command::SetTempoPoint { .. }
            );
            let scratch = tempo_cmd.then(|| (bus.project().clone(), cmd.clone()));
            // Review 4: a tempo command in four runs as a gesture — merged frames of it,
            // sometimes widened by another target — which must be its last frame as one
            // edit (measured from where it began) and one undo step.
            let gesture = matches!(
                cmd,
                Command::SetTempo { .. }
                    | Command::SetTempoTrack { .. }
                    | Command::SetTempoPoint { .. }
            ) && grng.below(4) == 0;
            let result = if gesture {
                let pre = bus.project().clone();
                let (key, wide) = (
                    MergeKey::of(&("fuzz", seed, 0)),
                    MergeKey::of(&("fuzz", seed, 1)),
                );
                let first = bus.execute_merging(cmd.clone(), origin, key);
                if first.is_ok() {
                    let mut last = cmd.clone();
                    for _ in 0..1 + grng.below(6) {
                        let frame = jittered(&last, &mut grng);
                        if bus.execute_merging(frame.clone(), origin, key).is_ok() {
                            last = frame;
                        }
                    }
                    if grng.below(2) == 0 {
                        let both = Command::Batch {
                            label_key: "cmd.controllers.move".into(),
                            commands: vec![
                                last.clone(),
                                Command::SetMasterPan {
                                    pan: grng.f32(-1.0, 1.0),
                                },
                            ],
                        };
                        if bus.widen_merging(both.clone(), origin, key, wide).is_ok() {
                            last = both;
                        }
                    }
                    bus.end_gesture();
                    gestures += 1;
                    let mut once = CommandBus::new(pre);
                    once.execute(last, origin)
                        .unwrap_or_else(|e| panic!("seed {seed}: the last frame alone: {e:?}"));
                    assert!(
                        once.project().tracks == bus.project().tracks
                            && once.project().tempo_points == bus.project().tempo_points
                            && once.project().tempo_bpm == bus.project().tempo_bpm,
                        "seed {seed}: a gesture is not its last frame as one edit after {shown}"
                    );
                }
                first
            } else {
                bus.execute(cmd, origin)
            };
            if let (Some(before), true) = (starts.as_ref(), result.is_ok()) {
                kept_frames += takes_kept(before, &windows_of(bus.project()), bus.project(), plain)
                    .unwrap_or_else(|e| panic!("seed {seed}: {e} after {shown}"));
            }
            // Review 4: a tempo edit refused is refused for itself, never for a window it
            // would have kept.
            if let (Some((mut p, c)), Err(e)) = (scratch, &result) {
                assert!(
                    c.apply(&mut p).is_err(),
                    "seed {seed}: refused by its windows ({e:?}) after {shown}"
                );
            }
            if matches!(result, Err(CommandError::Frozen(_))) {
                froze[3] += 1;
            }
            // Round 31 (ADR 0069): each kind applied, and refused.
            if let Some(k) = midi_k {
                midi[k][usize::from(result.is_err())] += 1;
            }
            if delay {
                delayed[usize::from(result.is_err())] += 1;
            }
            let ok = result.is_ok();
            // An invalid warp never comes in, by any command (round 29's third review: a
            // kept comp window's was let in unseen when its own check was gone).
            assert!(
                !(invalid_warp && ok),
                "seed {seed}: an invalid warp came in after {shown}"
            );
            refused_warps += usize::from(invalid_warp);
            // Whatever was applied or refused, every frozen sound is the one frozen.
            cantus_core::freeze::consistent(bus.project()).unwrap_or_else(|t| {
                panic!("seed {seed}: {t:?} no longer sounds as frozen after {shown}")
            });
            // Schema 32: a split comp window's half is the comp's; a copy or a paste is not.
            if ok {
                for (t, c, half) in &made {
                    let clip = bus.project().track(*t).and_then(|t| t.clip(*c)).unwrap();
                    assert_eq!(clip.comp, *half, "seed {seed}: clip {c:?}");
                }
            }
            // Every group's members share their content, whatever was applied or refused.
            links::check(bus.project())
                .unwrap_or_else(|e| panic!("seed {seed}: link invariant broken: {e}"));
            if ok {
                applied += 1;
                if let Some(k) = kind {
                    exercised[k] += 1;
                }
                if let Some(k) = route {
                    routed[k] += 1;
                }
                if let Some(k) = pitch {
                    pitched[k] += 1;
                }
                if let Some(k) = modulator {
                    modded[k] += 1;
                }
                if let Some(k) = warp {
                    warped[k] += 1;
                }
                if let Some(k) = comp {
                    comped[k] += 1;
                }
                if let Some(k) = lanes {
                    laned[k] += 1;
                }
                if let Some(k) = tempo {
                    tempoed[k] += 1;
                }
                if let Some(k) = isolation {
                    isolated[k] += 1;
                }
                if let Some(k) = freezing {
                    froze[k] += 1;
                }
                if let Some(k) = mapped {
                    mappings[k] += 1;
                }
                // Every warp stays valid through whatever any command did to its clip
                // (split, trim, glue, loops, links, comps — round 29's review), the
                // windows alternate comps keep included (third review).
                for t in &bus.project().tracks {
                    let kept = t.comps.iter().flat_map(|c| c.windows.iter());
                    for c in t.clips.iter().chain(kept) {
                        if let Some(w) = c.audio.as_ref().and_then(|a| a.warp.as_ref()) {
                            assert!(w.is_valid(), "seed {seed}: an invalid warp on {:?}", c.id);
                        }
                    }
                }
                // next_id bookkeeping is not undoable; normalise it out of the comparison.
                let mut snap = bus.project().clone();
                snap.next_id = 0;
                checkpoints.push(snap);
            }
        }
        // The floor holds that a sequence of 120 draws mostly applies (the generator does not
        // refuse itself into a pass). With every arm of the effects side round and ADR 0147's
        // merged (fx/final), seed 90 applies 77 and every other seed 87 or more: seed 90's
        // track ends up where its linked-clip, cut-time and duplicate batches are refused, as
        // they must be (15 of its 43 refusals, each one of those families' own refusal
        // paths). The floor stays far above a degenerate generator's.
        // (Both floors are measured on the default seeds, 1 to 120; a seed run by hand
        // beyond them, `CANTUS_FUZZ_SEEDS`, is checked for its invariants alone.)
        assert!(
            seed > 120 || applied >= 75,
            "seed {seed}: too few commands applied ({applied})"
        );
        // r36:mix - the mix stream's own floor.
        assert!(
            seed > 120 || mixed_applied >= 3,
            "seed {seed}: too few mix commands applied ({mixed_applied})"
        );
        assert!(bus.project().tracks.len() + 1 >= 2 || applied > 0);

        // Walk back: each undo must yield the previous checkpoint.
        for i in (1..checkpoints.len()).rev() {
            let label = bus.undo_label_key().map(str::to_owned); // r46:clip-make: named on failure
            let undone = bus.undo();
            assert!(undone.is_some(), "seed {seed}: undo {i} ({label:?}) failed");
            links::check(bus.project())
                .unwrap_or_else(|e| panic!("seed {seed}: link invariant broken by undo: {e}"));
            let mut now = bus.project().clone();
            now.next_id = 0;
            let mut expected = checkpoints[i - 1].clone();
            expected.next_id = 0;
            assert_eq!(
                now,
                expected,
                "seed {seed}: mismatch after undo to checkpoint {} (undid {undone:?})",
                i - 1
            );
        }
        assert!(!bus.can_undo());

        // Walk forward again.
        #[allow(clippy::needless_range_loop)]
        for i in 1..checkpoints.len() {
            assert!(bus.redo().is_some(), "seed {seed}: redo {i} failed");
            let mut now = bus.project().clone();
            now.next_id = 0;
            assert_eq!(
                now, checkpoints[i],
                "seed {seed}: mismatch after redo to checkpoint {i}"
            );
        }
        assert!(!bus.can_redo());
    }
    // The coverage below counts the default 120 sequences; a hand-picked few
    // (`CANTUS_FUZZ_SEEDS`, a failure's seed) are checked for their invariants alone.
    if fuzz_seeds(1..=120).count() < 120 {
        return;
    }
    // The clipboard arms must really run: pastes of clips, ones that bring a file with
    // them, cuts of clips and of notes, and note pastes that grow their clip; and the link
    // arms: linked copies, Make unique, Link to (content replaced), an edit through a
    // sibling of a real group, a linked paste.
    for (k, n) in exercised.iter().enumerate() {
        assert!(*n > 0, "clipboard case {k} never applied: {exercised:?}");
    }
    // Every routing batch and every desk move must really apply somewhere (round 25).
    for (k, n) in routed.iter().enumerate() {
        assert!(*n > 0, "routing batch {k} never applied: {routed:?}");
    }
    assert!(
        pitched.iter().all(|n| *n > 0),
        "pitch edits never applied: {pitched:?}"
    );
    assert!(
        modded.iter().all(|n| *n > 0),
        "modulator commands never applied: {modded:?}"
    );
    assert!(
        isolated.iter().all(|n| *n > 0),
        "isolation choices never applied: {isolated:?}"
    );
    assert!(
        froze.iter().all(|n| *n > 0),
        "freeze commands never applied (or nothing refused): {froze:?}"
    );
    assert!(
        delayed.iter().all(|n| *n > 0),
        "kept delays never applied (or none refused): {delayed:?}"
    );
    assert!(
        comped.iter().all(|n| *n > 0),
        "comp commands never applied: {comped:?}"
    );
    assert!(
        laned.iter().all(|n| *n > 0),
        "lane and mode commands never applied: {laned:?}"
    );
    assert!(
        warped.iter().all(|n| *n > 0),
        "warp commands never applied: {warped:?}"
    );
    assert!(refused_warps > 0, "no invalid warp was ever sent in");
    assert!(
        tempoed.iter().all(|n| *n > 0),
        "tempo commands never applied: {tempoed:?}"
    );
    assert!(
        midi.iter().all(|k| k[0] > 0),
        "round 31's commands never applied: {midi:?}"
    );
    assert!(
        midi[..2].iter().all(|k| k[1] > 0) && midi[2][1] > 0 && midi[3][1] > 0,
        "round 31's commands never refused: {midi:?}"
    );
    assert!(
        scored[0] > 0 && scored[1] > 0,
        "score settings never applied or never refused: {scored:?}"
    );
    // r33:mpe
    assert!(
        mpe_done[0] > 0 && mpe_done[1] > 0,
        "expression edits never applied or never refused: {mpe_done:?}"
    );
    assert!(
        sessioned[..SESSION_NOTHING].iter().all(|k| k[0] > 0),
        "round 33's session commands never applied: {sessioned:?}"
    );
    assert!(
        sessioned[..SESSION_REFUSABLE].iter().all(|k| k[1] > 0),
        "round 33's session commands never refused: {sessioned:?}"
    );
    assert!(
        launched.iter().all(|n| *n > 0),
        "round 33's session mappings never applied or never refused: {launched:?}"
    );
    // r36:editor — marks set, cleared and gone with their source; marks out of range refused.
    assert!(
        marked[0][0] > 0 && marked[1][1] > 0 && marked[2][0] > 0 && marked[3][0] > 0,
        "round 36's marks never applied or never refused: {marked:?}"
    );
    // r36:ara — bound and let go at least once each; a binding on a note clip (or a
    // linked, warped or pitch-edited one) refused.
    assert!(
        ara_done[0][0] > 0
            && ara_done[1][0] > 0
            && ara_done[2][1] > 0
            && ara_done[3][0] > 0
            && ara_done[4][0] > 0,
        "round 36's ARA bindings never applied or never refused: {ara_done:?}"
    );
    // r34:stems — each kind applied at least once, a provenance on no source refused.
    assert!(
        provenanced.iter().all(|k| k[0] > 0) && provenanced[0][1] > 0,
        "round 34's provenance never applied or never refused: {provenanced:?}"
    );
    // r36:external - every kind applied at least once, the refused one refused.
    assert!(
        externaled[..EXTERNAL_KINDS - 1].iter().all(|k| k[0] > 0)
            && externaled[EXTERNAL_KINDS - 1][1] > 0,
        "round 36's external units never applied or never refused: {externaled:?}"
    );
    // r37:drums - every kind applied at least once; a pad sent to a strip that is not
    // there, and a merge of a kit that is not split, refused.
    assert!(
        padded.iter().all(|k| k[0] > 0) && padded[3][1] > 0,
        "round 37's pad outputs never applied or never refused: {padded:?}"
    );
    // fxd:contract - every controller command applied at least once but the two that must
    // be refused, and those always refused.
    assert!(
        [0, 1, 2, 4, 6, 7].iter().all(|&k| controlled[k][0] > 0)
            && [3, 5]
                .iter()
                .all(|&k| controlled[k][0] == 0 && controlled[k][1] > 0),
        "the controller commands never applied or never refused: {controlled:?}"
    );
    // fx3:tabula - every kind applied at least once but the two that must be refused, and
    // those always refused; an unknown pedal refused for every command that names one.
    assert!(
        boarded[..11].iter().all(|k| k[0] > 0)
            && boarded[11..].iter().all(|k| k[0] == 0 && k[1] > 0)
            && boarded[2..7].iter().all(|k| k[1] > 0)
            && boarded[9..11].iter().all(|k| k[1] > 0),
        "the board commands never applied or never refused: {boarded:?}"
    );
    // fxc:comparatio - a list of references applied and refused.
    assert!(
        referenced[0] > 0 && referenced[1] > 0,
        "Comparatio's references never applied or never refused: {referenced:?}"
    );
    // r36:mix - every kind applied at least once, and the checked ones refused.
    assert!(
        mixed.iter().all(|k| k[0] > 0) && mixed[1][1] > 0 && mixed[4][1] > 0 && mixed[14][1] > 0,
        "round 36's mix commands never applied or never refused: {mixed:?}"
    );
    assert!(
        kept_frames > 0,
        "no tempo edit ran over an unwarped audio window"
    );
    assert!(gestures > 0, "no tempo gesture ran");
    assert!(
        mappings.iter().all(|n| *n > 0),
        "controller mapping commands never applied: {mappings:?}"
    );
}

/// Whether `commands` change the window or loop of a clip other than `clip`.
fn has_other_window(commands: &[Command], clip: Option<ClipId>) -> bool {
    commands.iter().any(|c| match c {
        Command::SetClipBounds { clip: id, .. }
        | Command::SetClipOffset { clip: id, .. }
        | Command::SetClipLoop { clip: id, .. } => Some(*id) != clip,
        _ => false,
    })
}

/// Which clipboard case a generated command is, for the coverage check: 0 a clip paste,
/// 1 a paste that inserts a file, 2 a cut of clips, 3 a cut of notes, 4 a note paste
/// that grows its clip, 5 a time cut that cuts something, 6 one that leaves a piece of
/// a looping automation clip (the loop-phase crop); 7 a linked copy, 8 a Make unique, 9 a
/// Link to that replaced a content, 10 an edit through a sibling, 11 a linked paste; 12 a
/// note paste that grew a linked clip's siblings with it, 13 a track bringing its own link
/// group.
fn clipboard_kind(cmd: &Command) -> Option<usize> {
    let Command::Batch {
        label_key,
        commands,
    } = cmd
    else {
        return None;
    };
    let has = |f: fn(&Command) -> bool| commands.iter().any(f);
    match label_key.as_str() {
        "cmd.paste_clips"
            if has(|c| matches!(c, Command::InsertClip { clip, .. } if clip.link.is_some())) =>
        {
            Some(11)
        }
        "cmd.duplicate_clips" if !commands.is_empty() => Some(7),
        "cmd.make_unique" if !commands.is_empty() => Some(8),
        "cmd.link_clips" if has(|c| matches!(c, Command::SetClipContent { .. })) => Some(9),
        "fuzz.sibling_edit" => Some(10),
        "fuzz.linked_track" => Some(13),
        "cmd.paste"
            if {
                let pasted_into = commands.iter().find_map(|c| match c {
                    Command::InsertNotes { clip, .. } => Some(*clip),
                    _ => None,
                });
                has_other_window(commands, pasted_into)
            } =>
        {
            Some(12)
        }
        "cmd.paste_clips" if has(|c| matches!(c, Command::InsertAudioSource { .. })) => Some(1),
        "cmd.paste_clips" if has(|c| matches!(c, Command::InsertClip { .. })) => Some(0),
        "cmd.cut_clips" if !commands.is_empty() => Some(2),
        "cmd.cut_notes" => Some(3),
        "cmd.paste"
            if has(|c| {
                matches!(
                    c,
                    Command::SetClipBounds { .. } | Command::SetClipLoop { .. }
                )
            }) =>
        {
            Some(4)
        }
        "cmd.cut_time"
            if has(|c| {
                matches!(c, Command::InsertClip { clip, .. }
                    if clip.automation.is_some() && clip.content_length.is_none())
            }) =>
        {
            Some(6)
        }
        "cmd.cut_time"
            if has(|c| {
                matches!(
                    c,
                    Command::RemoveClip { .. } | Command::SetClipBounds { .. }
                )
            }) =>
        {
            Some(5)
        }
        _ => None,
    }
}

#[test]
fn commands_serialize_roundtrip() {
    let mut p = Project::default();
    let t = p.make_track("x");
    let cmd = Command::Batch {
        label_key: "k".into(),
        commands: vec![
            Command::InsertTrack {
                index: 0,
                track: Box::new(t),
            },
            Command::SetTempo { bpm: 133.3 },
            Command::SetInstrumentParam {
                track: TrackId(1),
                param: FirmusParam::Cutoff.into(),
                value: 800.0,
            },
            Command::SetInstrumentParam {
                track: TrackId(1),
                param: InstrumentParam::Pulsus {
                    pad: PadId(2),
                    field: PadField::Decay,
                },
                value: 0.2,
            },
            Command::SetPadName {
                track: TrackId(1),
                pad: PadId(2),
                name: "Caja".into(),
            },
            Command::SetPadLayers {
                track: TrackId(1),
                pad: PadId(2),
                layers: vec![PadLayer::new("snare.wav")],
            },
        ],
    };
    let json = serde_json::to_string(&cmd).unwrap();
    let back: Command = serde_json::from_str(&json).unwrap();
    assert_eq!(back, cmd);
}

/// One pitch edit (ADR 0054) on an audio clip, made the way the editor makes it: the
/// current edit (or the notes of a pretend analysis), one of the edit functions, one
/// `SetClipPitch`. One time in eight it is refused: not valid, or not an audio clip.
fn pitch_command(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::pitch::{edit, PitchEdit, PitchKey, PitchNote, PitchOp};
    let audio: Vec<(TrackId, Clip)> = project
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter().map(move |c| (t.id, c.clone())))
        .filter(|(_, c)| c.audio.is_some())
        .collect();
    let Some((track, clip)) =
        (!audio.is_empty()).then(|| audio[rng.below(audio.len() as u64) as usize].clone())
    else {
        // No audio clip yet: a source and a clip over it, in one step.
        let tid = project.tracks[rng.below(project.tracks.len() as u64) as usize].id;
        let s = AudioSource {
            id: AudioSourceId(project.alloc_id()),
            name: "voice".into(),
            path: "C:/rec/voice.wav".into(),
            sample_rate: 48_000,
            channels: 1,
            frames: 48_000 * 8,
            sha256: None,
            recorded: true,
        };
        let c = project.make_audio_clip("voice", s.id, Ticks::ZERO, Ticks::beats(16));
        return Command::Batch {
            label_key: "fuzz.voice".into(),
            commands: vec![
                Command::InsertAudioSource { source: s },
                Command::InsertClip {
                    track: tid,
                    clip: Box::new(c),
                },
            ],
        };
    };
    let fresh = || {
        let mut notes = Vec::new();
        let mut at = 2_000 + rng.below(20_000);
        for id in 0..1 + rng.below(6) as u32 {
            let len = 4_800 + rng.below(40_000);
            let end = (at + len).min(48_000 * 8);
            if end <= at + 1_000 {
                break;
            }
            let sung = 48.0 + rng.f32(0.0, 24.0);
            notes.push(PitchNote::sung(id, at, end, sung, rng.f32(-40.0, -6.0)));
            at = end + rng.below(12_000);
        }
        PitchEdit {
            rate: 48_000,
            frames: 48_000 * 8,
            analyser: 1,
            key: PitchKey {
                tonic: rng.below(12) as u8,
                scale: rng.below(13) as u8,
            },
            notes,
            bypass: false,
        }
    };
    let current = clip.audio.as_ref().and_then(|a| a.pitch.clone());
    let mut e = current.map(|b| *b).unwrap_or_else(fresh);
    let ids: Vec<u32> = e.notes.iter().map(|n| n.id).collect();
    let id = ids.first().copied().unwrap_or(0);
    let op = match rng.below(13) {
        12 => {
            return Command::SetTrackPitchOpen {
                id: track,
                open: rng.below(2) == 0,
            };
        }
        0 => PitchOp::Notes,
        1 => {
            edit::move_pitch(&mut e, &ids, rng.f32(-5.0, 5.0));
            PitchOp::Pitch
        }
        2 => {
            let f = edit::Field::ALL[rng.below(5) as usize];
            edit::set_field(&mut e, &ids, f, rng.f32(-12.0, 12.0));
            f.op()
        }
        3 => {
            if let Some(n) = e.note(id).cloned() {
                edit::set_timing(
                    &mut e,
                    id,
                    n.start + rng.below(4_000),
                    n.end + rng.below(9_000),
                );
            }
            PitchOp::Timing
        }
        4 => {
            if let Some(n) = e.note(id).cloned() {
                let at = n.src_start + rng.below((n.src_end - n.src_start).max(1));
                edit::split(&mut e, id, at, None);
            }
            PitchOp::Split
        }
        5 => {
            edit::join(&mut e, &ids[..ids.len().min(2)]);
            PitchOp::Join
        }
        6 => {
            edit::correct_pitch(&mut e, &ids, rng.f32(0.0, 1.0));
            PitchOp::CorrectPitch
        }
        7 => {
            edit::quantise(&mut e, &ids, |f| f / 6_000 * 6_000);
            PitchOp::Quantise
        }
        8 => {
            e.key.tonic = rng.below(12) as u8;
            PitchOp::Key
        }
        9 => {
            e.bypass = !e.bypass;
            PitchOp::Compare
        }
        10 => {
            return Command::SetClipPitch {
                track,
                clip: clip.id,
                pitch: None,
                op: PitchOp::Reset,
            };
        }
        _ => {
            // Refused: a valid edit sent to a clip that is not audio (the guard that
            // refuses it is the one under test), or an invalid edit on the audio clip.
            let other = project
                .tracks
                .iter()
                .flat_map(|t| t.clips.iter().map(move |c| (t.id, c)))
                .find(|(_, c)| c.audio.is_none())
                .map(|(t, c)| (t, c.id));
            let (target, edit) = match other.filter(|_| rng.below(2) == 0) {
                Some(t) => (t, e),
                None => {
                    if let Some(n) = e.notes.get_mut(0) {
                        n.end = e.frames + 1;
                    } else {
                        e.rate = 0;
                    }
                    ((track, clip.id), e)
                }
            };
            return Command::SetClipPitch {
                track: target.0,
                clip: target.1,
                pitch: Some(Box::new(edit)),
                op: PitchOp::Notes,
            };
        }
    };
    Command::SetClipPitch {
        track,
        clip: clip.id,
        pitch: Some(Box::new(e)),
        op,
    }
}

/// A target a modulator can drive in `project` (or, one time in ten, a stale one).
fn mod_target(rng: &mut Lcg, project: &Project) -> AutoTarget {
    let strip = || project.strips.first().map(|s| s.id);
    match rng.below(10) {
        0 => AutoTarget::MasterGain,
        1 => AutoTarget::MasterWidth,
        2 if !project.tracks.is_empty() => {
            AutoTarget::TrackPan(project.tracks[rng.below(project.tracks.len() as u64) as usize].id)
        }
        3 if !project.strips.is_empty() => AutoTarget::StripGain(strip_at(rng, project)),
        4 if !project.strips.is_empty() => AutoTarget::StripPan(strip_at(rng, project)),
        5 => match project.all_modulators().nth(rng.below(4) as usize) {
            Some((_, m)) => AutoTarget::ModAmount(m.id),
            None => AutoTarget::MasterPan,
        },
        6 => AutoTarget::Plugin {
            effect: EffectId(rng.below(50)),
            id: rng.below(8) as u32,
        },
        7 => match strip() {
            Some(s) => AutoTarget::Send {
                strip: s,
                to: strip_at(rng, project),
            },
            None => AutoTarget::MasterPan,
        },
        9 => AutoTarget::TrackGain(TrackId(9_999_999)),
        _ => AutoTarget::MasterPan,
    }
}

/// One modulator command, as the Modulators panel, *Modulate…* and a depth drag issue
/// them: a new modulator on a track, a strip or the master with routes; one removed; one
/// edited (a source setting, a route added or removed, a depth, muted, renamed). One time
/// in eight the edit is not valid, or names a modulator that is not there (refused).
fn modulator_command(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::modulator::*;
    let existing: Vec<Modulator> = project.all_modulators().map(|(_, m)| m.clone()).collect();
    let pick = rng.below(4);
    if pick == 0 || existing.is_empty() {
        let host = match rng.below(3) {
            0 if !project.tracks.is_empty() => {
                ModHost::Track(project.tracks[rng.below(project.tracks.len() as u64) as usize].id)
            }
            1 if !project.strips.is_empty() => ModHost::Strip(strip_at(rng, project)),
            _ => ModHost::Master,
        };
        let kind = ModKind::ALL[rng.below(5) as usize];
        let mut m = Modulator::new(ModulatorId(project.alloc_id()), kind);
        for _ in 0..rng.below(4) {
            let target = mod_target(rng, project);
            if m.route(&target).is_none() && target != AutoTarget::ModAmount(m.id) {
                m.routes.push(ModRoute {
                    target,
                    depth: rng.f32(-1.0, 1.0),
                });
            }
        }
        let len = project.modulators(host).map_or(0, |l| l.len());
        return Command::InsertModulator {
            host,
            index: rng.below(len as u64 + 1) as usize,
            modulator: Box::new(m),
        };
    }
    let m = &existing[rng.below(existing.len() as u64) as usize];
    if pick == 1 {
        return Command::RemoveModulator {
            id: if rng.below(8) == 0 {
                ModulatorId(8_888_888)
            } else {
                m.id
            },
        };
    }
    let mut e = m.clone();
    match rng.below(7) {
        0 => {
            let target = mod_target(rng, project);
            if e.route(&target).is_none() && target != AutoTarget::ModAmount(e.id) {
                e.routes.push(ModRoute {
                    target,
                    depth: rng.f32(-1.0, 1.0),
                });
            }
        }
        1 if !e.routes.is_empty() => {
            let i = rng.below(e.routes.len() as u64) as usize;
            e.routes.remove(i);
        }
        2 if !e.routes.is_empty() => {
            let i = rng.below(e.routes.len() as u64) as usize;
            e.routes[i].depth = rng.f32(-1.0, 1.0);
        }
        3 => e.muted = !e.muted,
        4 => e.amount = rng.f32(0.0, 1.0),
        5 => e.name = format!("M{}", rng.below(100)),
        _ => {
            e.source = ModKind::ALL[rng.below(5) as usize].source();
            match &mut e.source {
                ModSource::Lfo(l) => {
                    l.rate = if rng.below(2) == 0 {
                        ModRate::Hz {
                            hz: rng.f32(0.05, 20.0),
                        }
                    } else {
                        ModRate::Sync {
                            division: rng.below(17) as u8,
                        }
                    };
                    l.retrigger = if rng.below(2) == 0 {
                        Retrigger::Note
                    } else {
                        Retrigger::Song
                    };
                }
                ModSource::Step(s) => {
                    s.steps = (0..1 + rng.below(32)).map(|_| rng.f32(-1.0, 1.0)).collect();
                    s.glide = rng.f32(0.0, 1.0);
                }
                ModSource::Envelope(env) => env.sustain = rng.f32(0.0, 1.0),
                ModSource::Follower(f) => f.release_ms = rng.f32(1.0, 2000.0),
                ModSource::Random(r) => r.seed = rng.below(1000) as u32,
                // fxd: the controllers have a stream of their own (`fxd_controller_command`).
                ModSource::XyPad(_) | ModSource::Formula(_) => {}
            }
        }
    }
    if rng.below(8) == 0 {
        e.amount = 3.0; // not valid: refused
    }
    Command::SetModulator {
        modulator: Box::new(e),
    }
}

/// One comping command: a real seam made and moved — two playing-lane audio windows made
/// to meet (bounds set, or two new windows on a source) and their seam moved, one batch —
/// or, one time in four, a seam asked of two clips that do not meet (refused); a window's
/// seam crossfade set (a ninth of them beyond the most: refused); or the track's comps
/// replaced — a copy of a lane-0 clip kept under a fresh id in a second comp, or an empty
/// list.
fn comp_command(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::comp::{letter, seam_window, Comp};
    let ti = rng.below(project.tracks.len() as u64) as usize;
    let track = project.tracks[ti].clone();
    let lane0: Vec<&Clip> = track.clips.iter().filter(|c| c.lane == 0).collect();
    match rng.below(5) {
        0 if rng.below(4) == 0 => {
            // Two clips that do not meet (or one with itself): refused.
            let c = lane0.first().map_or(ClipId(8_888_887), |c| c.id);
            Command::SetCompSeam {
                track: track.id,
                left: c,
                right: c,
                at: Ticks::beats(1),
            }
        }
        0 => {
            let held = cantus_core::warp::held_tempo(project);
            let windows: Vec<&Clip> = lane0
                .iter()
                .copied()
                .filter(|c| seam_window(c, &held))
                .collect();
            let pair = windows
                .windows(2)
                .find(|w| w[0].start < w[1].start)
                .map(|w| (w[0].clone(), w[1].clone()));
            let mut commands = Vec::new();
            let (l, r) = match pair {
                Some((mut l, r)) => {
                    commands.push(Command::SetClipBounds {
                        track: track.id,
                        clip: l.id,
                        start: l.start,
                        length: r.start - l.start,
                    });
                    l.length = r.start - l.start;
                    (l, r)
                }
                None => {
                    let src = match project.audio_pool.first() {
                        Some(s) => s.id,
                        None => {
                            let id = AudioSourceId(project.alloc_id());
                            commands.push(Command::InsertAudioSource {
                                source: AudioSource {
                                    id,
                                    name: "take".into(),
                                    path: "take.wav".into(),
                                    sample_rate: 48_000,
                                    channels: 1,
                                    frames: 48_000 * 60,
                                    sha256: None,
                                    recorded: true,
                                },
                            });
                            id
                        }
                    };
                    let at = Ticks::beats(rng.below(16) as i64);
                    let l = project.make_audio_clip("a", src, at, Ticks::beats(2));
                    let mut r =
                        project.make_audio_clip("b", src, at + Ticks::beats(2), Ticks::beats(2));
                    r.offset = Ticks::beats(2);
                    for c in [&l, &r] {
                        commands.push(Command::InsertClip {
                            track: track.id,
                            clip: Box::new(c.clone()),
                        });
                    }
                    (l, r)
                }
            };
            let lo = l.start.0 + 1;
            let hi = r.end().0.max(lo + 1);
            commands.push(Command::SetCompSeam {
                track: track.id,
                left: l.id,
                right: r.id,
                at: Ticks(lo + rng.below((hi - lo) as u64) as i64),
            });
            Command::Batch {
                label_key: "cmd.set_comp_seam".into(),
                commands,
            }
        }
        3 => match lane0.get(rng.below(lane0.len() as u64 + 1) as usize) {
            // A clip made a comp window, or no longer one.
            Some(c) => Command::SetClipComp {
                track: track.id,
                clip: c.id,
                comp: rng.below(3) != 0,
            },
            None => Command::SetClipComp {
                track: track.id,
                clip: ClipId(8_888_886),
                comp: true,
            },
        },
        4 => {
            // A comp window split (its right half the comp's), duplicated and pasted —
            // linked and not, over itself (never a window).
            let Some(c) = lane0
                .iter()
                .find(|c| c.length > Ticks(1) && c.automation.is_none())
            else {
                return Command::SetTrackComps {
                    track: track.id,
                    comps: Vec::new(),
                    active: 0,
                };
            };
            let mut w = (*c).clone();
            let mut commands = Vec::new();
            if !w.comp {
                w.comp = true;
                commands.push(Command::SetClipComp {
                    track: track.id,
                    clip: w.id,
                    comp: true,
                });
            }
            let before = project.clone();
            let mut ids = || project.alloc_id();
            let at = w.start + Ticks(1 + rng.below((w.length.0 - 1) as u64) as i64);
            // Strictly inside the window: the split is always made (its half is the batch's
            // first clip inserted).
            commands.extend(clipboard::split(&before, track.id, &w, at, &mut ids).unwrap());
            let copy = clipboard::copy_of(&w, w.start, &mut ids);
            commands.push(Command::InsertClip {
                track: track.id,
                clip: Box::new(copy),
            });
            let (pre, linked) = links::Linker::new().copy(track.id, &w, w.end(), &mut ids);
            commands.extend(pre);
            commands.push(Command::InsertClip {
                track: track.id,
                clip: Box::new(linked),
            });
            Command::Batch {
                label_key: "cmd.comp_window_copies".into(),
                commands,
            }
        }
        1 => match lane0.iter().find(|c| c.audio.is_some()) {
            Some(c) => {
                let mut a = c.audio.clone().unwrap();
                a.xfade = if rng.below(9) == 0 {
                    cantus_core::audio::MAX_XFADE + Ticks(1)
                } else {
                    Ticks(rng.below(cantus_core::audio::MAX_XFADE.0 as u64 + 1) as i64)
                };
                Command::SetClipAudio {
                    track: track.id,
                    clip: c.id,
                    audio: Some(a),
                }
            }
            None => Command::SetTrackComps {
                track: track.id,
                comps: Vec::new(),
                active: 0,
            },
        },
        _ => {
            let mut comps = vec![Comp {
                name: letter(0),
                windows: Vec::new(),
            }];
            if let Some(c) = lane0.first() {
                let mut w = (*c).clone();
                w.id = ClipId(project.alloc_id());
                // An alternate comp keeps comp windows only (schema 32).
                w.comp = true;
                comps.push(Comp {
                    name: letter(1),
                    windows: vec![w],
                });
            }
            Command::SetTrackComps {
                track: track.id,
                active: if rng.below(8) == 0 { 7 } else { 0 },
                comps,
            }
        }
    }
}

// --- Round 29: one section per builder (the contract's placeholders) --------------------

/// Round 29, tempo (ADR 0060): tempo points, ramps, metre changes and markers — and the
/// song's metre (no arm drew `SetTimeSignature` before).
fn round29_tempo_command(rng: &mut Lcg, project: &mut Project) -> Command {
    // One draw from the shared generator, as the contract's placeholder took, so the other
    // arms' draws stay where the coverage checks count on them; the rest from our own.
    let rng = &mut Lcg(rng.below(1 << 30) ^ 0x7e3_9a11);
    // The model's invariant: a tempo track starts at tick 0 at the song's tempo, and the
    // metre list at the song's metre.
    if let Some(p) = project.tempo_points.first() {
        assert_eq!((p.tick, p.bpm), (Ticks::ZERO, project.tempo_bpm));
    }
    if let Some(m) = project.metre_changes.first() {
        assert_eq!((m.tick, m.signature), (Ticks::ZERO, project.time_signature));
    }
    let point = |rng: &mut Lcg, tick: i64| TempoPoint {
        tick: Ticks(tick),
        bpm: f64::from(rng.f32(40.0, 240.0)),
        ramp: rng.below(2) == 0,
    };
    let sigs = [(4, 4), (3, 4), (7, 8), (5, 4), (6, 8), (2, 2)];
    let sig = |rng: &mut Lcg| {
        let (n, d) = sigs[rng.below(sigs.len() as u64) as usize];
        TimeSignature::new(n, d)
    };
    let pts = project.tempo_points.clone();
    let len = pts.len() as u64;
    let map = project.tempo_map();
    let changes = project.metre_changes.clone();
    let markers = project.markers.clone();
    // Review 5: the audio windows of a track, for `SetClipAnchors`.
    // (track, [(clip, offset, slip, linked)])
    type Windows = Vec<(ClipId, Ticks, i32, bool)>;
    let audio: Vec<(TrackId, Windows)> = project
        .tracks
        .iter()
        .map(|t| {
            let w = t
                .clips
                .iter()
                .filter_map(|c| {
                    let a = c.audio.as_ref()?;
                    Some((c.id, c.offset, a.slip_frames, c.link.is_some()))
                })
                .collect::<Vec<_>>();
            (t.id, w)
        })
        .filter(|(_, w)| !w.is_empty())
        .collect();
    // Draw among the kinds the project can take now, so each is applied often enough.
    let can = |k: u64| match k {
        1 | 3 => !pts.is_empty(),
        2 => pts.len() > 1,
        5 | 6 => changes.len() > 1,
        9 | 10 => !markers.is_empty(),
        12 => !audio.is_empty(),
        _ => true,
    };
    let open: Vec<u64> = (0..13).filter(|k| can(*k)).collect();
    match open[rng.below(open.len() as u64) as usize] {
        0 if pts.is_empty() || rng.below(4) != 0 => {
            let bpm = project.tempo_bpm;
            let mut points = vec![TempoPoint {
                tick: Ticks::ZERO,
                bpm,
                ramp: rng.below(2) == 0,
            }];
            let mut tick = 0;
            for _ in 0..1 + rng.below(3) {
                tick += 960 + rng.below(30_000) as i64;
                points.push(point(rng, tick));
            }
            Command::SetTempoTrack { bpm, points }
        }
        0 => Command::SetTempoTrack {
            bpm: project.tempo_bpm,
            points: Vec::new(),
        },
        1 => {
            let index = 1 + rng.below(len.max(1)) as usize;
            let prev = pts.get(index - 1).map_or(0, |p| p.tick.0);
            let next = pts.get(index).map_or(prev + 20_000, |p| p.tick.0);
            let tick = prev + 1 + rng.below((next - prev - 1).max(1) as u64) as i64;
            Command::InsertTempoPoint {
                index,
                point: point(rng, tick),
            }
        }
        2 => Command::RemoveTempoPoint {
            index: 1 + rng.below(len.max(2) - 1) as usize,
        },
        3 => {
            let index = rng.below(len.max(1)) as usize;
            let tick = if index == 0 {
                0
            } else {
                let prev = pts[index - 1].tick.0;
                let next = pts.get(index + 1).map_or(prev + 20_000, |p| p.tick.0);
                prev + 1 + rng.below((next - prev - 1).max(1) as u64) as i64
            };
            Command::SetTempoPoint {
                index,
                point: point(rng, tick),
            }
        }
        4 => Command::SetMetreAt {
            tick: map.bar_tick(1 + rng.below(8) as i64),
            signature: sig(rng),
        },
        5 => Command::RemoveMetreAt {
            tick: changes
                .get(1 + rng.below(changes.len().max(2) as u64 - 1) as usize)
                .map_or(Ticks::ZERO, |m| m.tick),
        },
        6 => {
            let i = 1 + rng.below(changes.len().max(2) as u64 - 1) as usize;
            let from = changes.get(i).map_or(Ticks::ZERO, |m| m.tick);
            let mut without = changes.clone();
            if i < without.len() {
                without.remove(i);
            }
            let other = TempoMap::new(120.0, project.time_signature, &[], &without);
            let (bar, _, _) = other.bbt(from);
            Command::MoveMetre {
                from,
                to: other.bar_tick(bar - 1 + rng.below(3) as i64),
            }
        }
        7 => Command::SetMetreTrack {
            signature: project.time_signature,
            metres: match rng.below(3) {
                0 => Vec::new(),
                1 => vec![MetreChange {
                    tick: Ticks::ZERO,
                    signature: project.time_signature,
                }],
                // Review 2 (finding 26): a file's list, off the bar lines — a short bar
                // before a later change — so the edits' remainder path is fuzzed.
                _ => {
                    let pool = [(3, 4), (7, 8), (5, 4), (6, 8)];
                    let mut out = vec![MetreChange {
                        tick: Ticks::ZERO,
                        signature: project.time_signature,
                    }];
                    let mut at = 0i64;
                    for _ in 0..1 + rng.below(2) {
                        let bar = out.last().unwrap().signature.ticks_per_bar().0;
                        at += bar * (1 + rng.below(3) as i64) + 120 * rng.below(8) as i64;
                        let (n, d) = pool[rng.below(4) as usize];
                        out.push(MetreChange {
                            tick: Ticks(at),
                            signature: TimeSignature::new(n, d),
                        });
                    }
                    out
                }
            },
        },
        8 => Command::AddMarker {
            marker: Marker {
                id: MarkerId(project.alloc_id()),
                tick: Ticks(rng.below(40_000) as i64),
                name: format!("M{}", rng.below(100)),
                color: (rng.below(2) == 0).then(|| Color::PALETTE[rng.below(8) as usize]),
            },
        },
        9 => Command::RemoveMarker {
            id: markers
                .get(rng.below(markers.len().max(1) as u64) as usize)
                .map_or(MarkerId(u64::MAX), |m| m.id),
        },
        10 => {
            let Some(m) = markers.get(rng.below(markers.len().max(1) as u64) as usize) else {
                return Command::RemoveMarker {
                    id: MarkerId(u64::MAX),
                };
            };
            Command::SetMarker {
                marker: Marker {
                    tick: Ticks(rng.below(40_000) as i64),
                    name: format!("N{}", rng.below(100)),
                    ..m.clone()
                },
            }
        }
        12 => {
            // Some windows of one track re-anchored; a linked one's fine offset is kept
            // (nine times in ten: else refused, as it must be).
            let (track, w) = &audio[rng.below(audio.len() as u64) as usize];
            let mut anchors = Vec::new();
            for &(clip, offset, slip, linked) in w {
                if rng.below(2) == 0 {
                    continue;
                }
                let o = offset + Ticks(rng.below(2_000) as i64 - 1_000);
                let s = if linked && rng.below(10) != 0 {
                    slip
                } else {
                    slip + rng.below(200) as i32 - 100
                };
                anchors.push((clip, o, s));
            }
            Command::SetClipAnchors {
                track: *track,
                anchors,
            }
        }
        _ => Command::SetTimeSignature {
            time_signature: sig(rng),
        },
    }
}

/// Which tempo command a generated command is, for the coverage check (ADR 0060).
/// A tempo command's next frame in a gesture: its tempos nudged (a drag, a knob).
fn jittered(cmd: &Command, rng: &mut Lcg) -> Command {
    let mut nudge = |bpm: f64| (bpm * f64::from(rng.f32(0.9, 1.1))).clamp(30.0, 300.0);
    match cmd {
        Command::SetTempo { bpm } => Command::SetTempo { bpm: nudge(*bpm) },
        Command::SetTempoPoint { index, point } => Command::SetTempoPoint {
            index: *index,
            point: cantus_core::tempo::TempoPoint {
                bpm: nudge(point.bpm),
                ..*point
            },
        },
        Command::SetTempoTrack { bpm, points } => Command::SetTempoTrack {
            bpm: nudge(*bpm),
            points: points
                .iter()
                .map(|q| cantus_core::tempo::TempoPoint {
                    bpm: nudge(q.bpm),
                    ..*q
                })
                .collect(),
        },
        other => other.clone(),
    }
}

fn tempo_kind(cmd: &Command) -> Option<usize> {
    Some(match cmd {
        Command::SetTempoTrack { .. } => 0,
        Command::InsertTempoPoint { .. } => 1,
        Command::RemoveTempoPoint { .. } => 2,
        Command::SetTempoPoint { .. } => 3,
        Command::SetMetreAt { .. } => 4,
        Command::RemoveMetreAt { .. } => 5,
        Command::MoveMetre { .. } => 6,
        Command::SetMetreTrack { .. } => 7,
        Command::AddMarker { .. } => 8,
        Command::RemoveMarker { .. } => 9,
        Command::SetMarker { .. } => 10,
        Command::SetTimeSignature { .. } => 11,
        Command::SetClipAnchors { .. } => 12,
        _ => return None,
    })
}

/// Round 29, warp (ADR 0061): warp markers, modes and transposition on audio clips —
/// `SetClipWarp` with every edit, cleared, and one time in nine refused (an invalid warp,
/// or a valid one sent to a clip that is not audio).
fn round29_warp_command(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::warp::{Detected, Warp, WarpMode, WarpOp, WarpTail};
    let audio: Vec<(TrackId, Clip)> = project
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter().map(move |c| (t.id, c.clone())))
        .filter(|(_, c)| c.audio.is_some())
        .collect();
    let Some((track, clip)) =
        (!audio.is_empty()).then(|| audio[rng.below(audio.len() as u64) as usize].clone())
    else {
        // No audio clip yet: a loop and a clip over it, in one step.
        let tid = project.tracks[rng.below(project.tracks.len() as u64) as usize].id;
        let s = AudioSource {
            id: AudioSourceId(project.alloc_id()),
            name: "loop".into(),
            path: "C:/loops/drums 92.wav".into(),
            sample_rate: 44_100,
            channels: 2,
            frames: 44_100 * 6,
            sha256: None,
            recorded: false,
        };
        let c = project.make_audio_clip("loop", s.id, Ticks::ZERO, Ticks::beats(8));
        return Command::Batch {
            label_key: "fuzz.loop".into(),
            commands: vec![
                Command::InsertAudioSource { source: s },
                Command::InsertClip {
                    track: tid,
                    clip: Box::new(c),
                },
            ],
        };
    };
    let rate = clip
        .audio
        .as_ref()
        .and_then(|a| project.audio_source(a.source))
        .map_or(48_000, |s| s.sample_rate.max(1));
    let slip = clip.audio.as_ref().map_or(0, |a| a.slip_frames);
    let w = clip
        .audio
        .as_ref()
        .and_then(|a| a.warp.clone())
        .map(|b| *b)
        .unwrap_or_else(|| Warp::identity(rate, project.tempo_bpm, slip));
    let n = w.markers.len().max(1) as u64;
    let i = rng.below(n) as usize;
    let (next, op) = match rng.below(14) {
        // A marker that could not be added (one is there) is no add: counted as a set.
        0 => match w.add_marker(Ticks(rng.below(16 * 960) as i64)) {
            Some(n) => (n, WarpOp::AddMarker),
            None => (w, WarpOp::Set),
        },
        1 => (
            w.move_marker(i, Ticks(rng.below(16 * 960) as i64 - 960)),
            WarpOp::MoveMarker,
        ),
        2 => {
            let f = w.markers.get(i).map_or(0.0, |m| m.frame) + rng.f32(-900.0, 900.0) as f64;
            (w.move_content(i, f), WarpOp::MoveContent)
        }
        3 => (w.remove_marker(i), WarpOp::RemoveMarker),
        4 => {
            let hits: Vec<f64> = (0..8)
                .map(|k| k as f64 * 15_000.0 + rng.below(900) as f64)
                .collect();
            (
                w.quantise(
                    &hits,
                    Ticks(480),
                    rng.f32(0.0, 1.0),
                    Ticks::ZERO,
                    Ticks::beats(16),
                ),
                WarpOp::Quantise,
            )
        }
        5 => {
            let mut v = w;
            v.mode = WarpMode::ALL[rng.below(4) as usize];
            (v, WarpOp::Mode)
        }
        6 => {
            let mut v = w;
            v.cents = rng.below(4_801) as i32 - 2_400;
            (v, WarpOp::Transpose)
        }
        7 => {
            let mut v = w;
            v.formants = !v.formants;
            v.tail = WarpTail::ALL[rng.below(3) as usize];
            (
                v,
                if rng.below(2) == 0 {
                    WarpOp::Formants
                } else {
                    WarpOp::Tail
                },
            )
        }
        8 => {
            let mut v = w;
            v.follow = !v.follow;
            (v, WarpOp::Follow)
        }
        9 => (w.with_tempo(60.0 + rng.below(120) as f64), WarpOp::Tempo),
        10 => {
            let per = rate as f64 * 60.0 / 92.0;
            let beats: Vec<f64> = (0..16).map(|k| 1_000.0 + k as f64 * per).collect();
            let d = Detected {
                bpm: 92.0,
                confidence: rng.f32(0.0, 1.0),
                downbeat: 1_000.0,
                bars: Some(4),
            };
            (Warp::from_grid(rate, 92.0, &beats, 0, 4, d), WarpOp::Set)
        }
        11 => {
            return Command::SetClipWarp {
                track,
                clip: clip.id,
                warp: None,
                op: WarpOp::Reset,
            };
        }
        12 if rng.below(2) == 0 => (w.reset(), WarpOp::Reset),
        12 => {
            // The natural warp a first edit starts from (its own markers on the tempo
            // points and inside ramps), then one of its user's markers dragged across them
            // (round 29's second review).
            let n = Warp::natural_of(
                &project.tempo_map(),
                clip.start,
                clip.offset,
                clip.length,
                slip,
                rate,
            );
            let users: Vec<usize> = (0..n.markers.len())
                .filter(|&k| !n.markers[k].auto)
                .collect();
            let k = users[rng.below(users.len() as u64) as usize];
            let to = n.markers[k].tick + Ticks(rng.below(4 * 960) as i64 - 1_920);
            (n.move_marker(k, to), WarpOp::Set)
        }
        _ => {
            // Refused: a valid warp on a clip that is not audio, or an invalid warp — set
            // by `SetClipWarp`, or carried in by `SetClipAudio`, `InsertClip`,
            // `InsertTrack` or a kept comp window (round 29's reviews: every way in refuses
            // it).
            let mut bad = w.clone();
            bad.bpm = 0.0;
            match rng.below(5) {
                3 => {
                    let mut t = project.make_track(format!("W{}", project.next_id));
                    let mut c = clip.clone();
                    c.id = ClipId(project.alloc_id());
                    c.link = None;
                    c.audio.as_mut().unwrap().warp = Some(Box::new(bad));
                    t.clips.push(c);
                    return Command::InsertTrack {
                        index: 0,
                        track: Box::new(t),
                    };
                }
                4 => {
                    let mut c = clip.clone();
                    c.id = ClipId(project.alloc_id());
                    c.link = None;
                    c.lane = 0;
                    c.comp = true;
                    c.audio.as_mut().unwrap().warp = Some(Box::new(bad));
                    let t = project.track(track).unwrap();
                    let mut comps = t.comps.clone();
                    if comps.is_empty() {
                        comps.push(cantus_core::comp::Comp {
                            name: "A".into(),
                            windows: Vec::new(),
                        });
                    }
                    let active = t.active_comp.min(comps.len().saturating_sub(1) as u8);
                    comps.push(cantus_core::comp::Comp {
                        name: "W".into(),
                        windows: vec![c],
                    });
                    return Command::SetTrackComps {
                        track,
                        comps,
                        active,
                    };
                }
                _ => {}
            }
            match rng.below(3) {
                0 => {
                    let mut a = clip.audio.clone().unwrap();
                    a.warp = Some(Box::new(bad));
                    return Command::SetClipAudio {
                        track,
                        clip: clip.id,
                        audio: Some(a),
                    };
                }
                1 => {
                    let mut c = clip.clone();
                    c.id = ClipId(project.alloc_id());
                    c.link = None;
                    c.start += Ticks::beats(64);
                    c.audio.as_mut().unwrap().warp = Some(Box::new(bad));
                    return Command::InsertClip {
                        track,
                        clip: Box::new(c),
                    };
                }
                _ => {}
            }
            let other = project
                .tracks
                .iter()
                .flat_map(|t| t.clips.iter().map(move |c| (t.id, c)))
                .find(|(_, c)| c.audio.is_none())
                .map(|(t, c)| (t, c.id));
            let (target, warp) = match other.filter(|_| rng.below(2) == 0) {
                Some(t) => (t, w),
                None => {
                    let mut v = w;
                    v.bpm = 0.0;
                    ((track, clip.id), v)
                }
            };
            return Command::SetClipWarp {
                track: target.0,
                clip: target.1,
                warp: Some(Box::new(warp)),
                op: WarpOp::Set,
            };
        }
    };
    Command::SetClipWarp {
        track,
        clip: clip.id,
        warp: Some(Box::new(next)),
        op,
    }
}

/// Round 29, controllers (ADR 0062): controller mappings stored in the project — added at
/// any index, removed, replaced whole (a source learnt again, a target, a mode, a range,
/// a bend, takeover, feedback), and the refused ones (a malformed mapping, an id taken or
/// unknown).
fn round29_controller_command(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::controller::*;
    // One draw from the shared generator, as the contract's placeholder took; the rest
    // from our own.
    let rng = &mut Lcg(rng.below(1 << 30) ^ 0x5c0_77e1);
    let maps = project.controllers.mappings.clone();
    let mut targets = vec![
        MappingTarget::Param(AutoTarget::MasterGain),
        MappingTarget::Tempo,
        MappingTarget::Action("play-pause".into()),
        MappingTarget::SelectedTrack(DeskParam::Volume),
        MappingTarget::DeviceParam(3),
    ];
    for t in &project.tracks {
        targets.push(MappingTarget::TrackMute(t.id));
        targets.push(MappingTarget::TrackArm(t.id));
        targets.push(MappingTarget::Param(AutoTarget::TrackPan(t.id)));
    }
    for s in &project.strips {
        targets.push(MappingTarget::StripSolo(s.id));
        targets.push(MappingTarget::Param(AutoTarget::StripGain(s.id)));
        // Schema 40 (review 3): the strip's effects switch and record arm.
        targets.push(MappingTarget::StripFx(s.id));
        targets.push(MappingTarget::StripArm(s.id));
    }
    targets.push(MappingTarget::StripFx(cantus_core::StripId::MASTER));
    for (_, e) in project.all_effects() {
        targets.push(MappingTarget::EffectBypass(e.id));
        targets.push(MappingTarget::EffectMix(e.id));
    }
    // A target since removed: kept dormant.
    targets.push(MappingTarget::TrackSolo(TrackId(u64::MAX - 1)));
    let controls = [
        Control::Cc(21),
        Control::Cc14(7),
        Control::Note(36),
        Control::PitchBend,
        Control::Program(5),
        Control::ChannelPressure,
        Control::PolyPressure(60),
    ];
    let modes = [
        MapMode::Absolute,
        MapMode::Relative(Encoding::TwosComplement),
        MapMode::Relative(Encoding::SignBit),
        MapMode::Toggle,
        MapMode::Momentary,
        MapMode::Trigger,
    ];
    let takeovers = [Takeover::Jump, Takeover::Pickup, Takeover::Scale];
    let make = |rng: &mut Lcg, id: MappingId| Mapping {
        id,
        source: MidiSource {
            port: PortRef {
                name: ["", "Keys", "Pads"][rng.below(3) as usize].into(),
                ordinal: rng.below(2) as u8,
            },
            channel: (rng.below(3) > 0).then(|| rng.below(16) as u8),
            control: controls[rng.below(controls.len() as u64) as usize],
        },
        target: targets[rng.below(targets.len() as u64) as usize].clone(),
        mode: modes[rng.below(modes.len() as u64) as usize],
        min: rng.f32(0.0, 1.0),
        max: rng.f32(0.0, 1.0),
        curve: rng.f32(-1.0, 1.0),
        takeover: takeovers[rng.below(3) as usize],
        feedback: rng.below(2) == 0,
        sensitivity: rng.f32(0.25, 4.0),
        plugin: None,
    };
    let pick = |rng: &mut Lcg| {
        maps.get(rng.below(maps.len().max(1) as u64) as usize)
            .cloned()
    };
    let mods: Vec<ModulatorId> = project.all_modulators().map(|(_, m)| m.id).collect();
    match rng.below(12) {
        // A modulator's amount alone (review 1): an amount out of range now and then.
        10 | 11 => Command::SetModulatorAmount {
            id: mods
                .get(rng.below(mods.len().max(1) as u64) as usize)
                .copied()
                .unwrap_or(ModulatorId(u64::MAX)),
            amount: if rng.below(8) == 0 {
                1.5
            } else {
                rng.f32(0.0, 1.0)
            },
        },
        // Malformed: refused, nothing changes.
        0 => {
            let id = MappingId(rng.below(1 << 20) + 1);
            let mut m = make(rng, id);
            match rng.below(3) {
                0 => m.min = 2.0,
                1 => m.source.channel = Some(16),
                _ => m.sensitivity = 0.0,
            }
            Command::InsertMapping {
                index: 0,
                mapping: Box::new(m),
            }
        }
        1 | 2 => match pick(rng) {
            Some(m) => Command::RemoveMapping { id: m.id },
            None => Command::RemoveMapping {
                id: MappingId(u64::MAX),
            },
        },
        3..=5 => match pick(rng) {
            Some(old) => {
                let mut m = make(rng, old.id);
                if rng.below(2) == 0 {
                    // Learnt again: only the source changes.
                    m = Mapping {
                        source: m.source,
                        ..old
                    };
                }
                Command::SetMapping {
                    mapping: Box::new(m),
                }
            }
            None => Command::SetMapping {
                mapping: Box::new(make(rng, MappingId(u64::MAX))),
            },
        },
        _ => {
            // An id already in the map now and then: refused.
            let id = match pick(rng) {
                Some(m) if rng.below(6) == 0 => m.id,
                // Not from the project's ids: the other arms' draws stay where they were.
                _ => MappingId((1 << 40) + rng.below(1 << 30)),
            };
            Command::InsertMapping {
                index: rng.below(maps.len() as u64 + 2) as usize,
                mapping: Box::new(make(rng, id)),
            }
        }
    }
}

/// Round 29, isolation (ADR 0063): where a hosted plug-in runs — an insert's choice, a
/// track's instrument's, back to the default (`None`), and the refused ones (a native
/// slot, a track whose instrument is not hosted).
fn round29_hosting_command(rng: &mut Lcg, project: &mut Project) -> Command {
    let choices = [
        None,
        Some(PluginIsolation::Within),
        Some(PluginIsolation::Together),
        Some(PluginIsolation::ByVendor),
        Some(PluginIsolation::Individually),
    ];
    let isolation = choices[rng.below(choices.len() as u64) as usize];
    let hosted: Vec<(StripId, EffectId)> = project
        .all_effects()
        .filter(|(_, e)| e.spec.external.is_some())
        .map(|(s, e)| (s, e.id))
        .collect();
    let instruments: Vec<TrackId> = project
        .tracks
        .iter()
        .filter(|t| t.instrument.external().is_some())
        .map(|t| t.id)
        .collect();
    match rng.below(8) {
        // A refused one: a native slot, or a track that hosts no plug-in.
        0 => match project
            .all_effects()
            .find(|(_, e)| e.spec.external.is_none())
        {
            Some((strip, e)) => Command::SetPluginIsolation {
                strip,
                effect: e.id,
                isolation,
            },
            None => Command::SetInstrumentIsolation {
                track: TrackId(u64::MAX),
                isolation,
            },
        },
        1..=3 if !instruments.is_empty() => Command::SetInstrumentIsolation {
            track: instruments[rng.below(instruments.len() as u64) as usize],
            isolation,
        },
        _ if !hosted.is_empty() => {
            let (strip, effect) = hosted[rng.below(hosted.len() as u64) as usize];
            Command::SetPluginIsolation {
                strip,
                effect,
                isolation,
            }
        }
        // Nothing hosted yet: a hosted insert that comes with its choice made.
        _ => {
            let strip = project.strips[rng.below(project.strips.len() as u64) as usize].id;
            let mut slot = project.make_effect(EffectKind::External);
            let mut plugin = ExternalPlugin::new(PluginFormat::Vst3, "FUZZ0001", "Fuzz VST3");
            plugin.isolation = isolation;
            slot.spec = EffectSpec::external(plugin);
            let len = project.effects_of(strip).map_or(0, |e| e.len());
            Command::InsertEffect {
                strip,
                index: rng.below(len as u64 + 1) as usize,
                slot: Box::new(slot),
            }
        }
    }
}

/// Round 29, freeze (ADR 0064): freezing and unfreezing a strip or a track, now and then
/// with a key that is not the target's (refused). Every other arm then runs against the
/// frozen regions: the driver checks after every command that each frozen target's stored
/// key is still its content key (the edit lock's invariant).
fn round29_freeze_command(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::freeze;
    let frozen = project.frozen_targets();
    // A frozen target stays so until this arm runs again (about 48 commands), so the
    // other arms keep most of the project to themselves.
    if !frozen.is_empty() {
        return freeze::unfreeze_command(frozen[rng.below(frozen.len() as u64) as usize]);
    }
    let normal = round29_freeze_pick(rng, project);
    // A track's kept delay (a bounce's, review 3) set, changed or cleared now and then in
    // its place, with nothing frozen — drawn from a generator of its own, so every other
    // arm's draws stay as they were (the comp arms' rare cases need them); the lock is held
    // by freeze.rs's `a_track_delay_is_locked_inside_a_frozen_region`.
    let mut side = Lcg(rng.0 ^ 0x9E37_79B9_7F4A_7C15);
    if side.below(6) == 0 {
        let id = project.tracks[side.below(project.tracks.len() as u64) as usize].id;
        let lateness = match side.below(3) {
            0 => None,
            1 => Some(cantus_core::Lateness {
                frames: side.below(9_000),
                rate: 48_000,
            }),
            // Not one a bounce could keep: refused.
            _ => Some(cantus_core::Lateness {
                frames: u64::MAX / 2,
                rate: 1,
            }),
        };
        return Command::SetTrackLateness { id, lateness };
    }
    normal
}

/// The freeze arm's own pick with nothing frozen: an unfreeze of something live, a freeze,
/// or one refused.
fn round29_freeze_pick(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::freeze::{self, FreezeTarget};
    // Half the time an unfreeze of something live (a command that changes nothing).
    let pick_track = |rng: &mut Lcg| {
        FreezeTarget::Track(project.tracks[rng.below(project.tracks.len() as u64) as usize].id)
    };
    if rng.below(2) == 0 {
        return freeze::unfreeze_command(pick_track(rng));
    }
    // Mostly a track's source (a small lock), a strip a quarter of the time.
    let target = if !project.strips.is_empty() && rng.below(4) == 0 {
        FreezeTarget::Strip(project.strips[rng.below(project.strips.len() as u64) as usize].id)
    } else {
        pick_track(rng)
    };
    if rng.below(8) == 0 {
        // A key that is not the target's: refused.
        let frozen = Some(Frozen {
            content: "0".repeat(64),
        });
        return match target {
            FreezeTarget::Strip(strip) => Command::SetStripFrozen { strip, frozen },
            FreezeTarget::Track(track) => Command::SetTrackFrozen { track, frozen },
        };
    }
    match freeze::freeze_commands(project, target) {
        Ok(cmd) => cmd,
        Err(_) => freeze::unfreeze_command(target),
    }
}

/// Which freeze command a generated one is: 0 a strip frozen, 1 a track frozen (alone or
/// in the batch that disarms first), 2 an unfreeze.
fn freeze_kind(cmd: &Command) -> Option<usize> {
    let one = |c: &Command| match c {
        Command::SetStripFrozen {
            frozen: Some(_), ..
        } => Some(0),
        Command::SetTrackFrozen {
            frozen: Some(_), ..
        } => Some(1),
        Command::SetStripFrozen { frozen: None, .. }
        | Command::SetTrackFrozen { frozen: None, .. } => Some(2),
        _ => None,
    };
    match cmd {
        Command::Batch {
            label_key,
            commands,
        } if label_key == "cmd.freeze" => commands.last().and_then(one),
        c => one(c),
    }
}

/// One unwarped, non-looping audio window whose file is in the pool: by track and where
/// (a clip, or window `j` of alternate comp `i`).
#[derive(Clone, Debug)]
struct Win {
    key: (TrackId, Option<ClipId>, usize, usize),
    source: AudioSourceId,
    reverse: bool,
    linked: bool,
    start: Ticks,
    end: Ticks,
    origin: Ticks,
    slip: i32,
    rate: f64,
    /// The forward frame under its start (what it plays there; at its end, reversed).
    frame: f64,
    /// The line it reads: one number for every window of one take.
    line: f64,
    /// How far off its take's line it may sit, through the map it was measured in (0
    /// unlinked): half a tick at its content origin or at its entry, the longer
    /// (`tempo::keep::linked_reach`). Measured with the map of the project it was taken
    /// from — a window before an edit sat off its line by the *old* map's half tick, which
    /// a faster new tempo makes several times longer than the new one's (seed 33 with one
    /// arm more: 63 to 293 bpm, a linked window ten frames off its take's unlinked line
    /// where the new half tick is five).
    slack: f64,
}

fn windows_of(p: &Project) -> Vec<Win> {
    let map = p.tempo_map();
    let mut out = Vec::new();
    for t in &p.tracks {
        let clips = t.clips.iter().map(|c| ((t.id, Some(c.id), 0, 0), c));
        let comps = t.comps.iter().enumerate().flat_map(|(i, comp)| {
            comp.windows
                .iter()
                .enumerate()
                .map(move |(j, c)| ((t.id, None, i, j), c))
        });
        for (key, c) in clips.chain(comps) {
            let Some(a) = c.audio.as_ref() else { continue };
            if a.warp.as_ref().is_some_and(|w| w.follow)
                || c.content_length.is_some_and(|q| q < c.length)
            {
                continue;
            }
            let Some(src) = p.audio_source(a.source) else {
                continue;
            };
            let rate = f64::from(src.sample_rate.max(1));
            let frame = cantus_core::audio_time::offset_seconds(&map, c.start, c.offset) * rate
                + f64::from(a.slip_frames);
            let entry = if a.reverse { c.end() } else { c.start };
            let to = map.seconds_between_f64(0.0, entry.0 as f64) * rate;
            out.push(Win {
                key,
                source: a.source,
                reverse: a.reverse,
                linked: c.link.is_some(),
                start: c.start,
                end: c.end(),
                origin: c.start - c.offset,
                slip: a.slip_frames,
                rate,
                frame,
                line: if a.reverse { frame + to } else { frame - to },
                slack: if c.link.is_some() {
                    cantus_core::tempo::keep::linked_reach(&map, c.start - c.offset, entry, rate)
                } else {
                    0.0
                },
            });
        }
    }
    out
}

/// The take rule (ADR 0060 §4, review 4) between the windows before a tempo edit and
/// after: each line (one file, one direction, one line within a frame) keeps its frame
/// where it comes in — within half a frame, or half a tick at the song's slowest tempo when
/// linked — and every window stays on it; windows that shared an origin and a fine offset
/// share them still (`plain`: a tempo command alone, which moves no window itself). The
/// number of windows checked.
fn takes_kept(before: &[Win], after: &[Win], p: &Project, plain: bool) -> Result<usize, String> {
    let map = p.tempo_map();
    let slowest = p
        .tempo_points
        .iter()
        .map(|q| q.bpm)
        .fold(p.tempo_bpm, f64::min);
    let now: std::collections::HashMap<_, &Win> = after.iter().map(|w| (w.key, w)).collect();
    // Windows the edit left in place (a window the command moved is the command's).
    let live: Vec<(&Win, &Win)> = before
        .iter()
        .filter_map(|b| {
            let a = now.get(&b.key)?;
            (a.start == b.start && a.end == b.end && a.reverse == b.reverse).then_some((b, *a))
        })
        .collect();
    let reach = |w: &Win| {
        if w.linked {
            0.5 * 60.0 / (slowest * 960.0) * w.rate + 1e-6
        } else {
            0.5 + 1e-6
        }
    };
    // A linked window sits within half a tick of its take's line (review 5) — the tick
    // rounded at its content origin, or at its entry, the longer (review 6): within that
    // (and a frame) it is the take's. Half a tick *before* the edit, where it sat off its
    // line and where `keep` joined it to its take (`Win::slack`, measured in the map it
    // was taken from): the new map's half tick is shorter whenever the tempo rises.
    let slack = |w: &Win| w.slack;
    // The line each window is the take of (ADR 0060 §4): an unlinked window's own — the
    // exact lines; a linked one's, the nearest unlinked window's of its file and direction
    // within a frame and its slack, or its own when there is none (`true`: such linked
    // windows chain among themselves, within their slack); the pieces of a forward linked
    // window that share its origin and fine offset, as one. Round 41 (the takes-and-tempo
    // fuzz): a linked window within its slack of two exact lines joined them into one take.
    let anchors: std::collections::HashMap<_, (f64, bool)> = before
        .iter()
        .map(|w| {
            // A forward linked window's pieces (its origin and fine offset shared) are one.
            let pieces = before.iter().filter(|c| {
                std::ptr::eq(*c, w)
                    || (c.linked
                        && !c.reverse
                        && !w.reverse
                        && (c.source, c.origin, c.slip) == (w.source, w.origin, w.slip))
            });
            let anchor = if w.linked {
                pieces
                    .flat_map(|c| {
                        before
                            .iter()
                            .filter(move |u| {
                                !u.linked
                                    && (u.source, u.reverse) == (c.source, c.reverse)
                                    && (u.line - c.line).abs() <= 1.0 + c.slack
                            })
                            .map(move |u| (u.line, (u.line - c.line).abs()))
                    })
                    .min_by(|x, y| x.1.total_cmp(&y.1))
                    .map_or((w.line, true), |(l, _)| (l, false))
            } else {
                (w.line, false)
            };
            (w.key, anchor)
        })
        .collect();
    // The takes: windows of one file and direction whose lines are within a frame — or,
    // linked with no exact line near, within their slack — chained (a line a frame from
    // another a frame from a third is one take, as `keep` chains them).
    let near = |o: &Win, b: &Win| {
        let ((x, xa), (y, ya)) = (anchors[&o.key], anchors[&b.key]);
        let reach = if xa && ya {
            slack(o).max(slack(b))
        } else {
            0.0
        };
        o.source == b.source && o.reverse == b.reverse && (x - y).abs() <= 1.0 + reach
    };
    let mut take_of: Vec<usize> = (0..before.len()).collect();
    fn root(t: &mut [usize], mut i: usize) -> usize {
        while t[i] != i {
            t[i] = t[t[i]];
            i = t[i];
        }
        i
    }
    for i in 0..before.len() {
        for j in i + 1..before.len() {
            if near(&before[i], &before[j]) {
                let (x, y) = (root(&mut take_of, i), root(&mut take_of, j));
                take_of[x] = y;
            }
        }
    }
    let take_id: std::collections::HashMap<_, usize> = (0..before.len())
        .map(|i| (before[i].key, root(&mut take_of, i)))
        .collect();
    let mut checked = 0;
    for (i, (b, a)) in live.iter().enumerate() {
        // Its take: the windows left in place on its line.
        let take: Vec<&Win> = live
            .iter()
            .filter(|(o, _)| take_id[&o.key] == take_id[&b.key])
            .map(|(o, _)| *o)
            .collect();
        // Its head: where the line comes in.
        let head = *take
            .iter()
            .min_by_key(|o| if o.reverse { -o.end.0 } else { o.start.0 })
            .expect("itself");
        // The frame the take keeps where it comes in: its head's — or, when the head is
        // linked (whole ticks, up to half a tick off its take), its earliest unlinked
        // window's line there: a take is laid on an unlinked window's exact line (ADR 0060
        // §4, review 6). Round 41 (seed 33): a linked head stacked on an unlinked window
        // ten frames off it was taken as the line, and the unlinked window kept exactly
        // was called torn.
        let exact = take
            .iter()
            .filter(|o| !o.linked)
            .min_by_key(|o| o.start.0)
            .filter(|_| head.linked);
        let kept = head.frame + exact.map_or(0.0, |u| u.line - head.line);
        // Windows of the take entering with its head (stacked twins, within a frame or a
        // linked window's slack of it): any of them may be the one it keeps — as far off
        // as their lines are apart.
        let entry = |o: &Win| if o.reverse { o.end } else { o.start };
        let tie = take
            .iter()
            .filter(|o| !std::ptr::eq(**o, head) && entry(o) == entry(head))
            .map(|o| (o.line - head.line).abs())
            .fold(0.0, f64::max);
        // The frame the line plays at this window's entry now, from the head's kept entry.
        let run = if b.reverse {
            map.seconds_between(b.end, head.end)
        } else {
            map.seconds_between(head.start, b.start)
        };
        let want = kept + run * b.rate;
        // The head and the windows that shared its origin and fine offset: exactly on its
        // line (half a frame); the others on it within their own rounding and a frame.
        let with_head = !b.reverse
            && !head.reverse
            && !b.linked
            && !head.linked
            && (b.origin, b.slip) == (head.origin, head.slip);
        let tolerance = if std::ptr::eq(head, *b) {
            // A linked head is laid on its take's exact line by whole ticks (within a frame
            // of the one found here); with no unlinked window on it, on its own frame.
            reach(a) + if exact.is_some() { 1.0 } else { tie }
        } else if with_head {
            0.5 + 1e-6 + tie
        } else {
            reach(a) + reach(head) + 1.0 + slack(b) + tie
        };
        if (a.frame - want).abs() > tolerance {
            return Err(format!(
                "{:?}: frame {} where its take puts {want} (was {})",
                b.key, a.frame, b.frame
            ));
        }
        if plain {
            for (o, oa) in &live[i + 1..] {
                let shared = !b.reverse
                    && !o.reverse
                    && o.source == b.source
                    && o.linked == b.linked
                    && (o.origin, o.slip) == (b.origin, b.slip);
                if shared && (oa.origin, oa.slip) != (a.origin, a.slip) {
                    return Err(format!(
                        "{:?} and {:?} no longer share their origin",
                        b.key, o.key
                    ));
                }
            }
        }
        checked += 1;
    }
    Ok(checked)
}

/// Whether `cmd` carries an invalid warp in — set by `SetClipWarp`, or on a clip that
/// `SetClipAudio`, `InsertClip`, `InsertTrack` or a kept comp window brings (round 29's
/// third review): the fuzz asserts every one is refused.
fn carries_invalid_warp(cmd: &Command) -> bool {
    let bad = |w: &cantus_core::warp::Warp| !w.is_valid();
    let bad_clip = |c: &Clip| {
        c.audio
            .as_ref()
            .and_then(|a| a.warp.as_deref())
            .is_some_and(bad)
    };
    match cmd {
        Command::SetClipWarp { warp: Some(w), .. } => bad(w),
        Command::SetClipAudio { audio: Some(a), .. } => a.warp.as_deref().is_some_and(bad),
        Command::InsertClip { clip, .. } => bad_clip(clip),
        Command::InsertTrack { track, .. } => track.clips.iter().any(bad_clip),
        Command::SetTrackComps { comps, .. } => {
            comps.iter().flat_map(|c| c.windows.iter()).any(bad_clip)
        }
        Command::Batch { commands, .. } => commands.iter().any(carries_invalid_warp),
        _ => false,
    }
}

/// Round 29's third review (finding 36): the warp arm's every way of carrying an invalid
/// warp in — `SetClipWarp`, `SetClipAudio`, `InsertClip`, `InsertTrack` and a kept comp
/// window — drawn by the arm itself until each has come several times, is refused, and
/// leaves no invalid warp anywhere, the comps' kept windows included.
#[test]
fn every_way_the_warp_arm_carries_an_invalid_warp_in_is_refused() {
    let mut bus = CommandBus::default();
    let mut rng = Lcg(293);
    // A track and an audio clip for the arm to work on.
    let mut scratch = bus.project().clone();
    let track = scratch.make_track("Take");
    while bus.project().next_id < scratch.next_id {
        bus.new_note(Ticks::ZERO, Ticks::QUARTER, 60, 100);
    }
    bus.execute(
        Command::InsertTrack {
            index: 0,
            track: Box::new(track),
        },
        Origin::User,
    )
    .unwrap();
    let mut scratch = bus.project().clone();
    let first = round29_warp_command(&mut rng, &mut scratch);
    while bus.project().next_id < scratch.next_id {
        bus.new_note(Ticks::ZERO, Ticks::QUARTER, 60, 100);
    }
    bus.execute(first, Origin::User).unwrap();
    let mut seen = std::collections::BTreeMap::<&'static str, usize>::new();
    for _ in 0..200_000 {
        let mut scratch = bus.project().clone();
        let cmd = round29_warp_command(&mut rng, &mut scratch);
        if !carries_invalid_warp(&cmd) {
            continue;
        }
        while bus.project().next_id < scratch.next_id {
            bus.new_note(Ticks::ZERO, Ticks::QUARTER, 60, 100);
        }
        let kind = match &cmd {
            Command::SetClipWarp { .. } => "SetClipWarp",
            Command::SetClipAudio { .. } => "SetClipAudio",
            Command::InsertClip { .. } => "InsertClip",
            Command::InsertTrack { .. } => "InsertTrack",
            Command::SetTrackComps { .. } => "SetTrackComps",
            _ => "other",
        };
        let before = bus.project().tracks.clone();
        assert!(
            bus.execute(cmd, Origin::User).is_err(),
            "{kind}: an invalid warp came in"
        );
        assert_eq!(
            bus.project().tracks,
            before,
            "{kind}: refused, yet it changed"
        );
        *seen.entry(kind).or_default() += 1;
        if seen.len() == 5 && seen.values().all(|n| *n >= 3) {
            break;
        }
    }
    assert!(
        seen.len() == 5 && seen.values().all(|n| *n >= 3),
        "the arm's refusals drawn: {seen:?}"
    );
    for t in &bus.project().tracks {
        let kept = t.comps.iter().flat_map(|c| c.windows.iter());
        for c in t.clips.iter().chain(kept) {
            let w = c.audio.as_ref().and_then(|a| a.warp.as_ref());
            assert!(
                w.is_none_or(|w| w.is_valid()),
                "an invalid warp on {:?}",
                c.id
            );
        }
    }
}

/// Round 31 (ADR 0068): a note clip's controller lanes set whole — random kinds and curves,
/// cleared, and the refused ones (a kind no lane drives, two lanes of one kind, a point out
/// of range, an audio or automation clip) — through any member of a link group.
fn lanes_command(rng: &mut Lcg, project: &mut Project, tid: TrackId) -> Command {
    use cantus_core::clip_lanes::{ClipLane, LaneKind};
    let t = project.track(tid).expect("a track");
    let notes: Vec<ClipId> = t
        .clips
        .iter()
        .filter(|c| c.audio.is_none() && c.automation.is_none())
        .map(|c| c.id)
        .collect();
    let other: Option<ClipId> = t
        .clips
        .iter()
        .find(|c| c.audio.is_some() || c.automation.is_some())
        .map(|c| c.id);
    let kind = |rng: &mut Lcg| match rng.below(4) {
        0 => LaneKind::PitchBend,
        1 => LaneKind::Pressure,
        _ => LaneKind::Cc(if rng.below(16) == 0 {
            120
        } else {
            rng.below(120) as u8
        }),
    };
    let Some(&clip) = notes.get(rng.below(notes.len().max(1) as u64) as usize) else {
        return auto_mode_command(rng, project, tid);
    };
    let lanes = match rng.below(12) {
        0 => Vec::new(),
        1 => {
            let k = kind(rng);
            vec![
                ClipLane::new(k, random_points(rng)),
                ClipLane::new(k, random_points(rng)),
            ]
        }
        2 => vec![ClipLane {
            kind: LaneKind::PitchBend,
            points: vec![AutoPoint::new(Ticks(0), 2.0)],
        }],
        3 if other.is_some() => {
            return Command::SetClipLanes {
                track: tid,
                clip: other.unwrap(),
                lanes: vec![ClipLane::new(LaneKind::Cc(1), random_points(rng))],
            }
        }
        _ => {
            let mut v: Vec<ClipLane> = Vec::new();
            for _ in 0..1 + rng.below(3) {
                let k = kind(rng);
                if v.iter().all(|l| l.kind != k) {
                    v.push(ClipLane::new(k, random_points(rng)));
                }
            }
            v
        }
    };
    Command::SetClipLanes {
        track: tid,
        clip,
        lanes,
    }
}

/// Round 31 (ADR 0068): a track's or the master's automation mode.
fn auto_mode_command(rng: &mut Lcg, _project: &mut Project, tid: TrackId) -> Command {
    let mode = cantus_core::AutoMode::ALL[rng.below(4) as usize];
    if rng.below(3) == 0 {
        Command::SetMasterAutoMode { mode }
    } else {
        Command::SetTrackAutoMode { track: tid, mode }
    }
}

/// Round 31 (ADR 0069): a note-effect chain set whole (random kinds and settings, an id
/// another track holds or a value out of range: refused), one parameter set (a missing
/// effect or key refused), the key (a root past B refused), a clip's groove (a built-in, a
/// pooled one, none; out-of-range amounts or a groove not in the pool refused), a clip
/// played past the chain, the pool's grooves inserted (a duplicate id refused), removed (in
/// use: refused) and renamed, a groove committed into the notes and a clip baked.
fn round31_midi_command(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::groove::{ClipGroove, Groove, GrooveId, GrooveSource, SwingGrid};
    use cantus_core::notefx::{NoteEffect, NoteFxId, NoteFxType};
    let rng = &mut Lcg(rng.below(1 << 30) ^ 0x0031_0069);
    let rename = Command::SetProjectName {
        name: format!("P{}", rng.below(100)),
    };
    let note_clips: Vec<(TrackId, ClipId)> = project
        .tracks
        .iter()
        .flat_map(|t| {
            t.clips
                .iter()
                .filter(|c| c.audio.is_none() && c.automation.is_none())
                .map(move |c| (t.id, c.id))
        })
        .collect();
    let pick_track = |rng: &mut Lcg, p: &Project| {
        (!p.tracks.is_empty()).then(|| p.tracks[rng.below(p.tracks.len() as u64) as usize].id)
    };
    let source = |rng: &mut Lcg, p: &Project| match rng.below(3) {
        0 if !p.grooves.is_empty() => GrooveSource::Pool {
            id: p.grooves[rng.below(p.grooves.len() as u64) as usize].id,
        },
        1 => GrooveSource::Pool {
            id: GrooveId(u64::MAX - 3),
        },
        _ => GrooveSource::Swing {
            grid: if rng.below(2) == 0 {
                SwingGrid::Eighths
            } else {
                SwingGrid::Sixteenths
            },
            percent: [50u8, 54, 62, 71, 75, 90][rng.below(6) as usize],
        },
    };
    let pick_clip = |rng: &mut Lcg| {
        note_clips
            .get(rng.below(note_clips.len() as u64 + 1) as usize)
            .copied()
    };
    // An edit of something that is not there yet makes it first (a sequence reaches this
    // arm a few times only): a parameter needs a chain, a removal or a rename a groove.
    let chains = project.tracks.iter().any(|t| !t.note_fx.is_empty());
    let mut pick = rng.below(10);
    if pick == 1 && !chains && rng.below(4) != 0 {
        pick = 0;
    }
    if matches!(pick, 6 | 7) && project.grooves.is_empty() && rng.below(4) != 0 {
        pick = 5;
    }
    match pick {
        0 => {
            let Some(track) = pick_track(rng, project) else {
                return rename;
            };
            let mut chain = Vec::new();
            for _ in 0..rng.below(4) {
                let kind = NoteFxType::ALL[rng.below(3) as usize];
                let mut e = NoteEffect::new(NoteFxId(project.alloc_id()), kind);
                e.enabled = rng.below(5) != 0;
                for (i, p) in kind.make().params().iter().enumerate() {
                    if rng.below(2) == 0 {
                        e.kind.set_index(i, rng.f32(p.min, p.max));
                    }
                }
                chain.push(e);
            }
            // Now and then an id another track's chain holds, or a value out of range.
            let others: Vec<NoteFxId> = project
                .tracks
                .iter()
                .filter(|t| t.id != track)
                .flat_map(|t| t.note_fx.iter().map(|e| e.id))
                .collect();
            if !chain.is_empty() && !others.is_empty() && rng.below(6) == 0 {
                chain[0].id = others[0];
            }
            if !chain.is_empty() && rng.below(8) == 0 {
                if let cantus_core::NoteFxKind::Arp(a) = &mut chain[0].kind {
                    a.octaves = 9;
                }
            }
            Command::SetTrackNoteFx { track, chain }
        }
        1 => {
            let held: Vec<(TrackId, NoteFxId, NoteFxType)> = project
                .tracks
                .iter()
                .flat_map(|t| t.note_fx.iter().map(move |e| (t.id, e.id, e.kind.kind())))
                .collect();
            // fx/final — a held effect three times in four (the arm is reached a few times a
            // sequence only, and its other draws are refusals by design), else one not there.
            let at = if !held.is_empty() && rng.below(4) != 0 {
                rng.below(held.len() as u64) as usize
            } else {
                held.len()
            };
            let (track, effect, kind) = match held.get(at) {
                Some(h) => *h,
                None => match pick_track(rng, project) {
                    Some(t) => (t, NoteFxId(u64::MAX - 1), NoteFxType::Arp),
                    None => return rename,
                },
            };
            let params = kind.make().params();
            let (key, value) = if rng.below(10) == 0 {
                ("nope".to_string(), 1.0)
            } else {
                let p = params[rng.below(params.len() as u64) as usize];
                // In its range mostly; now and then past it (refused).
                let (lo, hi) = if rng.below(4) == 0 {
                    (p.min - 1.0, p.max + 1.0)
                } else {
                    (p.min, p.max)
                };
                (p.key.to_string(), rng.f32(lo, hi))
            };
            Command::SetNoteFxParam {
                track,
                effect,
                key,
                value,
            }
        }
        2 => Command::SetProjectKey {
            key: match rng.below(4) {
                0 => None,
                1 => Some(Key {
                    root: 13,
                    scale: ScaleKind::Major,
                }),
                _ => Some(Key::new(
                    rng.below(12) as u8,
                    ScaleKind::ALL[rng.below(ScaleKind::ALL.len() as u64) as usize],
                )),
            },
        },
        3 => {
            let Some((track, clip)) = pick_clip(rng) else {
                return rename;
            };
            let groove = (rng.below(4) != 0).then(|| ClipGroove {
                source: source(rng, project),
                timing: rng.f32(0.0, 1.6),
                velocity: rng.f32(0.0, 1.0),
                length: rng.f32(0.0, 1.0),
            });
            Command::SetClipGroove {
                track,
                clip,
                groove,
            }
        }
        4 => {
            let Some((track, clip)) = pick_clip(rng) else {
                return rename;
            };
            Command::SetClipSkipNoteFx {
                track,
                clip,
                skip: rng.below(2) == 0,
            }
        }
        5 => {
            let id = if !project.grooves.is_empty() && rng.below(6) == 0 {
                project.grooves[0].id
            } else {
                GrooveId(project.alloc_id())
            };
            let mut g = Groove::swing(SwingGrid::Sixteenths, 50 + rng.below(26) as u8);
            g.id = id;
            g.name = format!("G{}", id.0);
            if let Some(&(t, c)) = note_clips.first() {
                if let Some(x) = project
                    .track(t)
                    .and_then(|t| t.clip(c))
                    .and_then(|c| Groove::from_clip(id, c, Ticks::beats(4), Ticks::SIXTEENTH))
                {
                    g = x;
                }
            }
            Command::InsertGroove {
                index: rng.below(project.grooves.len() as u64 + 1) as usize,
                groove: Box::new(g),
            }
        }
        6 => match project
            .grooves
            .get(rng.below(project.grooves.len() as u64 + 1) as usize)
        {
            Some(g) => Command::RemoveGroove { id: g.id },
            None => Command::RemoveGroove {
                id: GrooveId(u64::MAX - 2),
            },
        },
        7 => match project.grooves.first() {
            Some(g) => {
                let mut g = g.clone();
                g.name = format!("R{}", rng.below(100));
                Command::SetGroove {
                    groove: Box::new(g),
                }
            }
            None => rename,
        },
        8 => {
            // Commit: the groove written into the notes, the groove taken off.
            let Some((track, clip)) = pick_clip(rng) else {
                return rename;
            };
            let c = project.track(track).and_then(|t| t.clip(clip)).unwrap();
            let notes = cantus_core::groove::committed(c, &project.grooves);
            Command::Batch {
                label_key: "cmd.notefx.commit".into(),
                commands: vec![
                    Command::SetNotes { track, clip, notes },
                    Command::SetClipGroove {
                        track,
                        clip,
                        groove: None,
                    },
                ],
            }
        }
        _ => {
            // Bake: the clip replaced by one that plays past the chain.
            let Some((track, clip)) = pick_clip(rng) else {
                return rename;
            };
            let c = project
                .track(track)
                .and_then(|t| t.clip(clip))
                .unwrap()
                .clone();
            let mut baked = project.make_clip(format!("{} (baked)", c.name), c.start, c.length);
            for n in c.notes.iter().take(8) {
                let note = project.make_note(n.start, n.length, n.pitch, n.velocity);
                baked.notes.push(note);
            }
            baked.skip_note_fx = true;
            Command::Batch {
                label_key: "cmd.notefx.bake".into(),
                commands: vec![
                    Command::RemoveClip { track, clip },
                    Command::InsertClip {
                        track,
                        clip: Box::new(baked),
                    },
                ],
            }
        }
    }
}

/// Which of round 31's commands `cmd` is, for the coverage check: 0 a chain set, 1 a
/// parameter, 2 the key, 3 a clip's groove, 4 a clip past the chain, 5 a groove inserted,
/// 6 removed, 7 a commit, 8 a bake.
fn round31_kind(cmd: &Command) -> Option<usize> {
    Some(match cmd {
        Command::SetTrackNoteFx { .. } => 0,
        Command::SetNoteFxParam { .. } => 1,
        Command::SetProjectKey { .. } => 2,
        Command::SetClipGroove { .. } => 3,
        Command::SetClipSkipNoteFx { .. } => 4,
        Command::InsertGroove { .. } => 5,
        Command::RemoveGroove { .. } => 6,
        Command::Batch { label_key, .. } if label_key == "cmd.notefx.commit" => 7,
        Command::Batch { label_key, .. } if label_key == "cmd.notefx.bake" => 8,
        _ => return None,
    })
}

/// Round 31 (ADR 0070): a clip's crossfade curve and gain envelope set through
/// `SetClipAudio`, two audio clips laid over each other (the bus crosses them when its
/// automatic crossfades are on), a crossfade's length moved by `crossfade::resize` — and
/// an envelope out of range or out of order, refused by `SetClipAudio` and `InsertClip`.
fn round31_editing_command(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::clip_gain::{GainEnvelope, GainPoint, ENV_MAX_DB, ENV_MIN_DB};
    use cantus_core::crossfade::{self, XfadeCurve};
    let ti = rng.below(project.tracks.len() as u64) as usize;
    let track = project.tracks[ti].clone();
    let audio: Vec<&Clip> = track.clips.iter().filter(|c| c.audio.is_some()).collect();
    let random_env = |rng: &mut Lcg| {
        let n = rng.below(6) as usize;
        let mut pts: Vec<GainPoint> = (0..n)
            .map(|_| {
                let mut p = GainPoint::new(
                    Ticks(rng.below(8 * 960) as i64),
                    rng.f32(ENV_MIN_DB, ENV_MAX_DB),
                );
                p.tension = rng.f32(-1.0, 1.0);
                p.shape = Shape::ALL[rng.below(Shape::ALL.len() as u64) as usize];
                p
            })
            .collect();
        pts.sort_by_key(|p| p.tick);
        GainEnvelope { points: pts }
    };
    match rng.below(5) {
        0 | 1 if !audio.is_empty() => {
            let c = audio[rng.below(audio.len() as u64) as usize];
            let mut a = c.audio.clone().unwrap();
            if rng.below(2) == 0 {
                a.cross = match rng.below(4) {
                    0 => None,
                    k => Some(XfadeCurve::ALL[k as usize - 1]),
                };
            } else if rng.below(6) == 0 {
                // Out of range: refused.
                let mut e = random_env(rng);
                e.points.push(GainPoint::new(Ticks(10), ENV_MAX_DB + 6.0));
                a.gain_env = Some(Box::new(e));
            } else {
                a.gain_env = (rng.below(4) > 0).then(|| Box::new(random_env(rng)));
            }
            Command::SetClipAudio {
                track: track.id,
                clip: c.id,
                audio: Some(a),
            }
        }
        2 => {
            // Two clips over each other, in one step (a paste over a clip).
            let mut commands = Vec::new();
            let src = match project.audio_pool.first() {
                Some(s) => s.id,
                None => {
                    let id = AudioSourceId(project.alloc_id());
                    commands.push(Command::InsertAudioSource {
                        source: AudioSource {
                            id,
                            name: "take".into(),
                            path: "take.wav".into(),
                            sample_rate: 48_000,
                            channels: 2,
                            frames: 48_000 * 60,
                            sha256: None,
                            recorded: true,
                        },
                    });
                    id
                }
            };
            let at = Ticks::beats(rng.below(16) as i64);
            let a = project.make_audio_clip("x", src, at, Ticks::beats(3));
            let mut b = project.make_audio_clip(
                "y",
                src,
                at + Ticks(1 + rng.below(3 * 960 - 1) as i64),
                Ticks::beats(3),
            );
            b.offset = Ticks::beats(4);
            if rng.below(3) == 0 {
                b.audio.as_mut().unwrap().gain_env = Some(Box::new(random_env(rng)));
            }
            for c in [a, b] {
                commands.push(Command::InsertClip {
                    track: track.id,
                    clip: Box::new(c),
                });
            }
            Command::Batch {
                label_key: "fuzz.overlap".into(),
                commands,
            }
        }
        3 => {
            // A crossfade's length moved, where there is an overlap.
            let pair = track.clips.iter().find_map(|r| {
                let o = crossfade::overlap_into(&track, r.id)?;
                Some((
                    track.clip(o.left_last)?.clone(),
                    track.clip(o.right_first)?.clone(),
                ))
            });
            match pair {
                Some((l, r)) => {
                    let len = Ticks(1 + rng.below(4 * 960) as i64);
                    let room = crossfade::room(project, &l, &r);
                    Command::Batch {
                        label_key: "cmd.clipfx.xfade_length".into(),
                        commands: crossfade::resize(track.id, &l, &r, len, room)
                            .unwrap_or_default(),
                    }
                }
                None => Command::SetProjectName {
                    name: "no overlap".into(),
                },
            }
        }
        _ => {
            // A clip carrying an envelope out of order: refused.
            let src = project
                .audio_pool
                .first()
                .map_or(AudioSourceId(9_997), |s| s.id);
            let mut c = project.make_audio_clip("bad", src, Ticks::ZERO, Ticks::beats(1));
            c.audio.as_mut().unwrap().gain_env = Some(Box::new(GainEnvelope {
                points: vec![GainPoint::new(Ticks(9), 0.0), GainPoint::new(Ticks(1), 0.0)],
            }));
            Command::InsertClip {
                track: track.id,
                clip: Box::new(c),
            }
        }
    }
}

/// Round 31 (ADR 0070): sequences of the editing arm and clip moves, every other one on a
/// bus whose automatic crossfades are on — each step undone back to where it began and
/// redone to where it ended, the crossfades an edit made going and coming with it; the bus
/// crosses overlaps by itself, envelopes are both applied and refused.
#[test]
fn editing_sequences_undo_and_redo_whole() {
    let mut auto_crossed = 0usize;
    let mut envs = [0usize; 2];
    for seed in 1..=60u64 {
        let mut rng = Lcg(seed.wrapping_mul(31).wrapping_add(7));
        let mut bus = CommandBus::default();
        if seed % 2 == 0 {
            bus.set_auto_crossfades(Some(cantus_core::crossfade::XfadeCurve::EqualPower));
        }
        let mut p = bus.project().clone();
        let t = p.make_track("Edit");
        while bus.project().next_id < p.next_id {
            bus.new_note(Ticks::ZERO, Ticks::QUARTER, 60, 100);
        }
        bus.execute(
            Command::InsertTrack {
                index: 0,
                track: Box::new(t),
            },
            Origin::User,
        )
        .unwrap();
        let snap = |b: &CommandBus| {
            let mut s = b.project().clone();
            s.next_id = 0;
            s
        };
        let crossed = |p: &Project| {
            p.tracks
                .iter()
                .flat_map(|t| t.clips.iter())
                .filter(|c| c.audio.as_ref().is_some_and(|a| a.cross.is_some()))
                .count()
        };
        let mut checkpoints = vec![snap(&bus)];
        for _ in 0..80 {
            let mut scratch = bus.project().clone();
            let audio: Vec<(TrackId, ClipId, Ticks)> = scratch
                .tracks
                .iter()
                .flat_map(|t| {
                    t.clips
                        .iter()
                        .filter(|c| c.audio.is_some())
                        .map(move |c| (t.id, c.id, c.length))
                })
                .collect();
            let cmd = if !audio.is_empty() && rng.below(3) == 0 {
                let (track, clip, length) = audio[rng.below(audio.len() as u64) as usize];
                Command::SetClipBounds {
                    track,
                    clip,
                    start: Ticks(rng.below(16 * 960) as i64),
                    length,
                }
            } else {
                round31_editing_command(&mut rng, &mut scratch)
            };
            while bus.project().next_id < scratch.next_id {
                bus.new_note(Ticks::ZERO, Ticks::QUARTER, 60, 100);
            }
            let env_cmd = matches!(
                &cmd,
                Command::SetClipAudio { audio: Some(a), .. } if a.gain_env.is_some()
            ) || matches!(&cmd, Command::InsertClip { clip, .. }
                if clip.audio.as_ref().is_some_and(|a| a.gain_env.is_some()));
            let before = crossed(bus.project());
            let auto = bus.auto_crossfades().is_some() && cantus_core::crossfade::may_overlap(&cmd);
            let result = bus.execute(cmd, Origin::User);
            if env_cmd {
                envs[usize::from(result.is_err())] += 1;
            }
            if result.is_ok() {
                if auto && crossed(bus.project()) > before {
                    auto_crossed += 1;
                }
                checkpoints.push(snap(&bus));
            }
        }
        for i in (1..checkpoints.len()).rev() {
            assert!(bus.undo().is_some(), "seed {seed}: undo {i}");
            assert_eq!(
                snap(&bus),
                checkpoints[i - 1],
                "seed {seed}: undo to {}",
                i - 1
            );
        }
        for (i, cp) in checkpoints.iter().enumerate().skip(1) {
            assert!(bus.redo().is_some(), "seed {seed}: redo {i}");
            assert_eq!(&snap(&bus), cp, "seed {seed}: redo to {i}");
        }
    }
    assert!(
        auto_crossed > 0,
        "the bus never crossed an overlap by itself"
    );
    assert!(
        envs.iter().all(|n| *n > 0),
        "gain envelopes never applied and refused: {envs:?}"
    );
}

/// r33:mpe — round 33 (ADR 0080): per-note expression on a random note of a random clip —
/// set, drawn, scaled, smoothed, thinned, flattened or cleared, now and then a malformed
/// curve or a note that is not there (refused) — or a hosted instrument's route.
fn round33_mpe_command(rng: &mut Lcg, project: &Project) -> Command {
    use cantus_core::external::ExprRoute;
    use cantus_core::model::note_expr::{ops, ExprEdit, ExprKind, ExprPoint, NoteExpr};
    // r33:mpe — the arrangement's notes, then the session clips' (ADR 0076): the same
    // draws, which land on a slot's note only once a slot holds one.
    let notes: Vec<(TrackId, ClipId, NoteId, Ticks)> = project
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter().map(move |c| (t, c)))
        .chain(project.tracks.iter().flat_map(|t| {
            t.slots
                .iter()
                .filter_map(|s| s.clip.as_ref())
                .map(move |sc| (t, &sc.clip))
        }))
        .flat_map(|(t, c)| c.notes.iter().map(move |n| (t.id, c.id, n.id, n.length)))
        .collect();
    if rng.below(6) == 0 || notes.is_empty() {
        let track = project
            .tracks
            .get(rng.below(project.tracks.len() as u64 + 1) as usize)
            .map_or(TrackId(u64::MAX - 5), |t| t.id);
        let route = match rng.below(4) {
            0 => None,
            i => Some(ExprRoute::ALL[i as usize - 1]),
        };
        // r42 fix-engine — how its hosted instrument is told the tuning (ADR 0156).
        if rng.below(2) == 0 {
            let by = cantus_core::external::TuningBy::ALL[rng.below(2) as usize];
            return Command::SetInstrumentTuningBy { track, by };
        }
        return Command::SetInstrumentExpression { track, route };
    }
    let (track, clip, id, len) = notes[rng.below(notes.len() as u64) as usize];
    let kind = ExprKind::ALL[rng.below(3) as usize];
    let edit = ExprEdit::ALL[rng.below(ExprEdit::ALL.len() as u64) as usize];
    let points: Vec<ExprPoint> = (0..1 + rng.below(12))
        .map(|i| {
            let at = (len.0 * i as i64) / 8;
            let v = match kind {
                ExprKind::Bend => ExprKind::Bend.store(rng.below(97) as f64 - 48.0),
                _ => ExprKind::Pressure.store(rng.below(101) as f64 / 100.0),
            };
            ExprPoint(at, v)
        })
        .collect();
    let mut e = NoteExpr::default();
    *e.curve_mut(kind) = match edit {
        ExprEdit::Smooth => ops::smooth(&points, kind, 2),
        ExprEdit::Thin => ops::thin(&points, ops::default_tolerance(kind)),
        ExprEdit::Scale => ops::scale(&points, kind, 0.5),
        ExprEdit::Flatten => ops::flatten(&points, kind, len.0),
        _ => points,
    };
    let mut expr = if edit == ExprEdit::Clear {
        None
    } else {
        e.normalised().boxed()
    };
    let mut note = id;
    match rng.below(10) {
        // A malformed curve: refused.
        0 => {
            expr = Some(Box::new(NoteExpr {
                bend: vec![ExprPoint(9, 0), ExprPoint(1, 0)],
                ..NoteExpr::default()
            }))
        }
        // A note that is not there: refused.
        1 => note = NoteId(u64::MAX - 7),
        _ => {}
    }
    Command::SetNoteExpr {
        track,
        clip,
        edit,
        notes: vec![(note, expr)],
    }
}

/// Round 32 (ADR 0075): a track's score settings, every field drawn — now and then a
/// transposition out of range, an empty name or a track that is not there (refused).
fn round32_score_command(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::notation::{ClefChoice, ReadingGrid, ScoreSettings, StaffChoice};
    let track = match project
        .tracks
        .get(rng.below(project.tracks.len() as u64 + 1) as usize)
    {
        Some(t) => t.id,
        None => TrackId(u64::MAX - 3),
    };
    let mut settings = ScoreSettings {
        clef: ClefChoice::ALL[rng.below(ClefChoice::ALL.len() as u64) as usize],
        staves: StaffChoice::ALL[rng.below(StaffChoice::ALL.len() as u64) as usize],
        split: (rng.below(2) == 0).then(|| rng.below(128) as u8),
        transpose: rng.below(25) as i8 - 12,
        dynamics: rng.below(2) == 0,
        grid: ReadingGrid::ALL[rng.below(ReadingGrid::ALL.len() as u64) as usize],
        name: (rng.below(3) == 0).then(|| format!("Part {}", rng.below(100))),
        ..Default::default() // r45:roll-views
    };
    match rng.below(8) {
        0 => settings.transpose = 100,
        1 => settings.name = Some("  ".into()),
        _ => {}
    }
    // r45:roll-views (ADR 0172, schema 94): from a second generator, seeded by the settings
    // drawn (the other arms' stream unchanged) — a tuning and capo, drum names, all rows, a
    // live zone and pedal; now and then a tuning, a name or a zone that cannot be stored.
    let mut r2 = Lcg((settings.transpose as u64)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(settings.split.unwrap_or(7) as u64 * 31 + 94));
    if r2.below(2) == 0 {
        let strings = 4 + r2.below(4) as usize;
        settings.tab = Some(cantus_core::tab::Tuning {
            open: (0..strings).map(|i| 64 - 5 * i as u8).collect(),
            capo: r2.below(8) as u8,
        });
    }
    if r2.below(3) == 0 {
        settings.drum_names = (0..r2.below(4))
            .map(|i| cantus_core::notation::DrumName {
                key: 35 + i as u8,
                name: format!("Drum {i}"),
            })
            .collect();
    }
    settings.all_rows = r2.below(2) == 0;
    // r46:drum-song (schema 99, ADR 0179): the drum grid's pieces folded or unfolded by hand.
    settings.drum_folds = (0..r2.below(3)) // r46:drum-song
        .map(|i| cantus_core::notation::DrumFold {
            piece: ["p1", "gm:hihat", "u:Snare"][i as usize].to_string(),
            open: r2.below(2) == 0,
        })
        .collect(); // r46:drum-song
    settings.tab_open = [None, Some(true), Some(false)][r2.below(3) as usize]; // r45 fix-ui (schema 95)
                                                                               // r45:tab-staff (schema 96): the staves a fretted part is engraved on, or the default.
    settings.tab_staff = [
        None,
        Some(cantus_core::notation::TabStaff::Staff),
        Some(cantus_core::notation::TabStaff::StaffAndTab),
        Some(cantus_core::notation::TabStaff::TabOnly),
    ][r2.below(4) as usize];
    if r2.below(3) == 0 {
        use cantus_core::notation::{LiveKey, LivePedal, LiveTech};
        settings.live = Some(LiveTech {
            keys: (0..r2.below(4))
                .map(|i| LiveKey {
                    key: 24 + i as u8,
                    tech: (i > 0).then(|| "palm_mute".to_string()),
                })
                .collect(),
            pedal: (r2.below(2) == 0).then(|| LivePedal {
                cc: 64,
                tech: "harmonic".into(),
            }),
        });
    }
    match r2.below(10) {
        0 => {
            settings.tab = Some(cantus_core::tab::Tuning {
                open: vec![],
                capo: 0,
            })
        }
        1 => settings.drum_names.push(cantus_core::notation::DrumName {
            key: 36,
            name: " ".into(),
        }),
        2 => {
            settings.live = Some(cantus_core::notation::LiveTech {
                keys: vec![cantus_core::notation::LiveKey {
                    key: 30,
                    tech: Some("no_such_technique".into()),
                }],
                pedal: None,
            })
        }
        // r46:drum-song: a fold with no piece is refused.
        3 => settings.drum_folds.push(cantus_core::notation::DrumFold {
            piece: String::new(),
            open: true,
        }), // r46:drum-song
        _ => {}
    }
    Command::SetTrackScore { track, settings }
}

/// Round 33 (ADR 0076): the kinds `round33_session_command` draws; the first
/// `SESSION_REFUSABLE` are now and then drawn refusable (and must be seen refused).
const SESSION_KINDS: usize = 20;
/// The kind counted when a builder had nothing to build (its stand-in is always refused).
const SESSION_NOTHING: usize = SESSION_KINDS - 1;
const SESSION_REFUSABLE: usize = 12;

/// A session clip of 1–2 bars with a few notes (now and then an audio clip on a source of
/// the pool, a start marker, no loop).
fn round33_clip(rng: &mut Lcg, project: &mut Project) -> cantus_core::session::SessionClip {
    use cantus_core::session::edit;
    let bars = 1 + rng.below(2) as i64;
    let mut c = {
        let mut ids = || project.alloc_id();
        edit::new_note_clip("Slot", Ticks::beats(4 * bars), &mut ids)
    };
    let sources: Vec<AudioSourceId> = project.audio_pool.iter().map(|s| s.id).collect();
    if !sources.is_empty() && rng.below(4) == 0 {
        let s = sources[rng.below(sources.len() as u64) as usize];
        c.clip.audio = Some(AudioRegion::of(s));
    } else {
        for i in 0..rng.below(5) {
            let pitch = 48 + rng.below(30) as u8;
            let n = project.make_note(Ticks::beats(i as i64), Ticks::QUARTER, pitch, 90);
            c.clip.notes.push(n);
        }
    }
    if rng.below(3) == 0 {
        c.clip.content_length = None;
    }
    if rng.below(3) == 0 {
        c.start = Some(Ticks::beats(rng.below(4) as i64));
    }
    c
}

fn round33_follow(rng: &mut Lcg, bad: bool) -> cantus_core::session::FollowActions {
    use cantus_core::session::*;
    FollowActions {
        on: rng.below(2) == 0,
        a: FollowAction::KINDS[rng.below(10) as usize],
        b: FollowAction::KINDS[rng.below(10) as usize],
        chance_a: rng.below(101) as u8,
        after: if rng.below(2) == 0 {
            FollowAfter::Linked
        } else {
            FollowAfter::Time(Ticks::beats(1 + rng.below(8) as i64))
        },
        count: if bad { 0 } else { 1 + rng.below(4) as u16 },
    }
}

/// Round 33 (ADR 0076): one of the session's commands or builders, every field drawn —
/// and, for the first `SESSION_REFUSABLE` kinds, now and then one a command must refuse.
fn round33_session_command(rng: &mut Lcg, project: &mut Project) -> (usize, Command) {
    use cantus_core::session::*;
    let q = Command::Session;
    let tracks: Vec<TrackId> = project.tracks.iter().map(|t| t.id).collect();
    let scenes: Vec<SceneId> = project.session.scenes.iter().map(|s| s.id).collect();
    let full: Vec<SlotRef> = project
        .tracks
        .iter()
        .flat_map(|t| {
            t.slots
                .iter()
                .filter(|s| s.clip.is_some())
                .map(move |s| SlotRef::new(t.id, s.scene))
        })
        .collect();
    let pick =
        |rng: &mut Lcg, v: &[SceneId]| v.get(rng.below(v.len() as u64 + 1) as usize).copied();
    let track = tracks.get(rng.below(tracks.len() as u64) as usize).copied();
    let scene = pick(rng, &scenes).unwrap_or(SceneId(u64::MAX - 7));
    let bad = rng.below(6) == 0;
    // A slot that holds a clip (now and then one that does not, or is not there), and
    // any slot of the grid (mostly empty ones).
    let full_slot = |rng: &mut Lcg| match full.len() {
        0 => SlotRef::new(track.unwrap_or(TrackId(u64::MAX - 5)), scene),
        _ if rng.below(8) == 0 => SlotRef::new(TrackId(u64::MAX - 5), full[0].scene),
        n => full[rng.below(n as u64) as usize],
    };
    let any_slot = |rng: &mut Lcg| {
        let t = tracks
            .get(rng.below(tracks.len() as u64 + 1) as usize)
            .copied()
            .unwrap_or(TrackId(u64::MAX - 5));
        let s = scenes
            .get(rng.below(scenes.len() as u64 + 1) as usize)
            .copied()
            .unwrap_or(scene);
        SlotRef::new(t, s)
    };
    let k = rng.below(SESSION_NOTHING as u64) as usize;
    let cmd = match k {
        0 => {
            let id = if bad && !scenes.is_empty() {
                scenes[0]
            } else {
                SceneId(project.alloc_id())
            };
            let mut scene = Scene::new(id, format!("S{}", id.0));
            if rng.below(3) == 0 {
                scene.tempo = Some(60.0 + rng.below(120) as f64);
            }
            let mut slots = Vec::new();
            for t in &tracks {
                if rng.below(3) == 0 {
                    let clip = round33_clip(rng, project);
                    let slot = Slot {
                        scene: id,
                        clip: (rng.below(4) != 0).then_some(clip),
                        stop: rng.below(4) != 0,
                    };
                    if !slot.is_default() {
                        slots.push((*t, slot));
                    }
                }
            }
            q(SessionCommand::InsertScene {
                index: rng.below(scenes.len() as u64 + 1) as usize,
                scene: Box::new(scene),
                slots,
            })
        }
        1 => q(SessionCommand::RemoveScene { id: scene }),
        2 => q(SessionCommand::MoveScene {
            id: scene,
            to: rng.below(scenes.len() as u64 + 1) as usize,
        }),
        3 => q(match rng.below(5) {
            0 => SessionCommand::SetSceneName {
                id: scene,
                name: format!("N{}", rng.below(9)),
            },
            1 => SessionCommand::SetSceneColor {
                id: scene,
                color: Some(Color::rgb(rng.below(255) as u8, 9, 9)),
            },
            2 => SessionCommand::SetSceneTempo {
                id: scene,
                tempo: Some(if bad {
                    4.0
                } else {
                    90.0 + rng.below(60) as f64
                }),
            },
            3 => SessionCommand::SetSceneMetre {
                id: scene,
                metre: Some(TimeSignature::new(
                    3 + rng.below(5) as u8,
                    if bad { 5 } else { 8 },
                )),
            },
            _ => SessionCommand::SetSceneFollow {
                id: scene,
                follow: round33_follow(rng, bad),
            },
        }),
        4 => q(SessionCommand::SetSettings {
            settings: SessionSettings {
                launch_quantize: Quantize::ALL[rng.below(15) as usize],
                record_quantize: RecordQuantize::ALL[rng.below(9) as usize],
                seed: rng.below(1000),
                fixed_bars: (rng.below(2) == 0).then(|| 1 + rng.below(8) as u16),
            },
        }),
        5 => {
            let mut clip = round33_clip(rng, project);
            if bad {
                clip.start = Some(Ticks::beats(64));
            }
            q(SessionCommand::InsertSlotClip {
                slot: any_slot(rng),
                clip: Box::new(clip),
            })
        }
        6 => q(SessionCommand::RemoveSlotClip {
            slot: full_slot(rng),
        }),
        7 => q(SessionCommand::MoveSlotClip {
            from: full_slot(rng),
            to: any_slot(rng),
        }),
        8 => {
            let slot = full_slot(rng);
            q(match rng.below(3) {
                0 => SessionCommand::SetSlotLaunch {
                    slot,
                    launch: LaunchSettings {
                        mode: LaunchMode::ALL[rng.below(4) as usize],
                        quantize: Quantize::ALL[rng.below(15) as usize],
                        legato: rng.below(2) == 0,
                        velocity: if bad { -1.0 } else { rng.f32(0.0, 1.0) },
                    },
                },
                1 => SessionCommand::SetSlotFollow {
                    slot,
                    follow: round33_follow(rng, bad),
                },
                _ => SessionCommand::SetSlotRegion {
                    slot,
                    region: SlotRegion {
                        start: (rng.below(2) == 0).then(|| Ticks::beats(rng.below(6) as i64)),
                        offset: Ticks::beats(rng.below(3) as i64),
                        length: Ticks::beats(1 + rng.below(8) as i64),
                        loop_length: (rng.below(2) == 0)
                            .then(|| Ticks::beats(1 + rng.below(4) as i64)),
                    },
                },
            })
        }
        9 => {
            let slot = full_slot(rng);
            let target = AutoTarget::TrackGain(slot.track);
            let env = Automation::new(target, vec![AutoPoint::new(Ticks::ZERO, rng.f32(0.0, 1.0))]);
            let mut envelopes = vec![env.clone()];
            if bad {
                envelopes.push(env);
            }
            q(SessionCommand::SetSlotEnvelopes { slot, envelopes })
        }
        10 => q(SessionCommand::SetSlotStop {
            slot: any_slot(rng),
            stop: rng.below(2) == 0,
        }),
        11 => {
            let slot = full_slot(rng);
            let clip = project
                .slot_clip(slot)
                .map(|c| c.id())
                .unwrap_or(ClipId(u64::MAX - 9));
            match rng.below(3) {
                0 => Command::SetClipLink {
                    track: slot.track,
                    clip,
                    link: Some(LinkId(u64::MAX - 1)),
                },
                1 => {
                    let n = project.make_note(Ticks::beats(1), Ticks::QUARTER, 64, 80);
                    Command::InsertNotes {
                        track: slot.track,
                        clip,
                        notes: vec![n],
                    }
                }
                _ => Command::SetClipName {
                    track: slot.track,
                    clip,
                    name: "Renamed".into(),
                },
            }
        }
        _ => {
            let p = project.clone();
            let slot = full.get(rng.below(full.len() as u64 + 1) as usize).copied();
            let index = rng.below(scenes.len() as u64 + 1) as usize;
            let pick_scene = pick(rng, &scenes);
            let some_clips: Vec<(TrackId, ClipId)> = p
                .tracks
                .iter()
                .flat_map(|t| t.clips.iter().map(move |c| (t.id, c.id)))
                .filter(|_| rng.below(3) == 0)
                .collect();
            let at = Ticks::beats(rng.below(32) as i64);
            let mut perf = edit::Performance::default();
            let mut t0 = Ticks::beats(rng.below(8) as i64);
            for s in &full {
                if rng.below(2) == 0 {
                    continue;
                }
                let until = t0 + Ticks::beats(1 + rng.below(12) as i64);
                let from = p.slot_clip(*s).unwrap().play_from();
                perf.held.push((s.track, t0, until));
                let gain = rng.f32(0.5, 1.0);
                perf.played.push(edit::Played {
                    slot: *s,
                    at: t0,
                    from,
                    until,
                    gain,
                    velocity: 1.0,
                    origin: t0,
                });
                t0 = until;
            }
            if rng.below(2) == 0 {
                perf.tempos
                    .push((Ticks::beats(4), 100.0 + rng.below(40) as f64));
            }
            let mut ids = || project.alloc_id();
            let built = match k {
                12 => pick_scene.and_then(|s| edit::duplicate_scene(&p, s, &mut ids)),
                13 => edit::capture_scene(&p, &full, index, "Cap", &mut ids),
                14 => edit::slots_from_arrangement(&p, &some_clips, index, &mut ids),
                15 => slot.and_then(|s| edit::slot_to_arrangement(&p, s, at, None, &mut ids)),
                16 => slot.and_then(|s| edit::consolidate_column(&p, s.track, &scenes, &mut ids)),
                17 => edit::consolidate_time(&p, at, at + Ticks::beats(4), 0, "Con", &mut ids),
                _ => edit::commit_performance(&p, &perf),
            };
            match built {
                Some(c) => c,
                None => {
                    return (
                        SESSION_NOTHING,
                        q(SessionCommand::SetSlotStop {
                            slot: SlotRef::new(TrackId(u64::MAX - 5), scene),
                            stop: false,
                        }),
                    )
                }
            }
        }
    };
    (k, cmd)
}

/// Round 33, launcher (ADR 0077): a mapping of one of the session's targets — a slot, a
/// scene, a stop button (of what is there, or of what is not: a dormant mapping is still
/// a mapping), the global quantisation — added or replaced; refused when malformed.
fn round33_launcher_command(rng: &mut Lcg, project: &Project) -> Command {
    use cantus_core::controller::{
        Control, MapMode, Mapping, MappingId, MappingTarget, MidiSource, PortRef,
    };
    use cantus_core::session::SceneId;
    let track = project
        .tracks
        .get(rng.below(project.tracks.len() as u64 + 1) as usize)
        .map_or(TrackId(u64::MAX - 5), |t| t.id);
    let scene = project
        .session
        .scenes
        .get(rng.below(project.session.scenes.len() as u64 + 1) as usize)
        .map_or(SceneId(u64::MAX - 5), |s| s.id);
    let target = match rng.below(4) {
        0 => MappingTarget::SessionSlot { track, scene },
        1 => MappingTarget::SessionScene(scene),
        2 => MappingTarget::SessionStop(track),
        _ => MappingTarget::SessionQuantize,
    };
    let source = MidiSource {
        port: PortRef {
            name: "Launchpad".into(),
            ordinal: 0,
        },
        channel: Some(rng.below(16) as u8),
        control: Control::Note(rng.below(128) as u8),
    };
    let existing = project
        .controllers
        .mappings
        .iter()
        .filter(|m| m.target.is_launcher() || m.target == MappingTarget::SessionQuantize)
        .count();
    let replace = existing > 0 && rng.below(3) == 0;
    let id = if replace {
        project
            .controllers
            .mappings
            .iter()
            .filter(|m| m.target.is_launcher() || m.target == MappingTarget::SessionQuantize)
            .nth(rng.below(existing as u64) as usize)
            .map(|m| m.id)
            .unwrap_or(MappingId(u64::MAX))
    } else {
        MappingId((1 << 44) + rng.below(1 << 30))
    };
    let mut m = Mapping::new(id, source, target, MapMode::Trigger);
    if rng.below(5) == 0 {
        // Malformed: refused, nothing changes.
        m.source.channel = Some(16);
    }
    if replace {
        Command::SetMapping {
            mapping: Box::new(m),
        }
    } else {
        Command::InsertMapping {
            index: rng.below(3) as usize,
            mapping: Box::new(m),
        }
    }
}

/// r34:stems — round 34 (ADR 0085): a file's provenance set (on a pool source, or on one
/// that is not there: refused), cleared, or the source removed with it (its inverse puts
/// both back). The kind, and the command.
fn round34_provenance_command(rng: &mut Lcg, project: &Project) -> (usize, Command) {
    let pool: Vec<_> = project.audio_pool.iter().map(|s| s.id).collect();
    let pick = |rng: &mut Lcg| {
        pool.get(rng.below(pool.len() as u64 + 1) as usize)
            .copied()
            .unwrap_or(cantus_core::AudioSourceId(u64::MAX - 7))
    };
    match rng.below(3) {
        0 => {
            let id = pick(rng);
            let p = cantus_core::Provenance {
                kind: "separated".into(),
                model: "htdemucs".into(),
                model_name: "HT-Demucs".into(),
                model_version: 1 + rng.below(3) as u32,
                licence: "MIT".into(),
                date: "2026-10-30".into(),
                from: format!("song {}", rng.below(9)),
                part: ["drums", "bass", "other", "vocals"][rng.below(4) as usize].into(),
            };
            (
                0,
                Command::SetAudioProvenance {
                    id,
                    provenance: Some(Box::new(p)),
                },
            )
        }
        1 => (
            1,
            Command::SetAudioProvenance {
                id: pick(rng),
                provenance: None,
            },
        ),
        _ => {
            // The pool's last source (with its provenance, when it has one): a removed
            // source comes back at the pool's end (`InsertAudioSource` appends), so only the
            // last one comes back where it was.
            let id = pool
                .last()
                .copied()
                .unwrap_or(cantus_core::AudioSourceId(u64::MAX - 7));
            (2, Command::RemoveAudioSource { id })
        }
    }
}

/// r36:editor — round 36 (ADR 0096 §6): a file's marks set (in range), set out of range
/// (refused), cleared, or the source removed with them (its inverse puts them back). The
/// kind, and the command.
fn round36_marks_command(rng: &mut Lcg, project: &Project) -> (usize, Command) {
    use cantus_core::{SourceMarker, SourceMarks, SourceRegion};
    let pool: Vec<_> = project
        .audio_pool
        .iter()
        .map(|s| (s.id, s.frames))
        .collect();
    let Some(&(id, frames)) = pool.get(rng.below(pool.len().max(1) as u64) as usize) else {
        return (
            1,
            Command::SetAudioSourceMarks {
                id: cantus_core::AudioSourceId(u64::MAX - 9),
                marks: Some(Box::default()),
            },
        );
    };
    let f = frames.max(8);
    match rng.below(4) {
        0 => {
            let a = rng.below(f / 2);
            let marks = SourceMarks {
                markers: vec![SourceMarker {
                    frame: a,
                    name: format!("m{}", rng.below(9)),
                }],
                regions: vec![SourceRegion {
                    start: a,
                    end: a + 1 + rng.below(f / 2 - 1),
                    name: String::new(),
                }],
                loop_points: (rng.below(2) == 0).then_some((0, f / 2)),
            };
            (
                0,
                Command::SetAudioSourceMarks {
                    id,
                    marks: Some(Box::new(marks)),
                },
            )
        }
        1 => {
            let marks = SourceMarks {
                loop_points: Some((f, f + 10)),
                ..SourceMarks::default()
            };
            (
                1,
                Command::SetAudioSourceMarks {
                    id,
                    marks: Some(Box::new(marks)),
                },
            )
        }
        2 => (2, Command::SetAudioSourceMarks { id, marks: None }),
        _ => {
            // The pool's last source, with its marks when it has them: a removed source comes
            // back at the pool's end, so only the last one comes back where it was.
            let id = pool.last().map(|p| p.0).unwrap_or(id);
            (3, Command::RemoveAudioSource { id })
        }
    }
}

// r35:dancer — round 35 (ADR 0087): sequences of their own, so the main test's projects
// (and every kind's coverage counted on them) stay the ones they were.
/// The dancer's commands (`drng`, a stream of their own) among the general generator's
/// (`rng`): undo all restores the start, redo all the end; each kind applied, the refusal
/// refused.
#[test]
fn a_dancers_commands_undo_and_redo_among_the_others() {
    let origins = [
        Origin::User,
        Origin::Script,
        Origin::Ai,
        Origin::Mcp,
        Origin::System,
    ];
    let mut danced = [[0usize; 2]; DANCE_KINDS];
    for seed in 1..=60u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x3C6E_F372).wrapping_add(35));
        let mut drng = Lcg(seed.wrapping_mul(0x2C9E_7D25).wrapping_add(49));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..80 {
            let mut scratch = bus.project().clone();
            let (k, cmd) = if drng.below(2) == 0 {
                let (k, c) = round35_dancer_command(&mut drng, &mut scratch);
                (Some(k), c)
            } else {
                (None, random_command(&mut rng, &mut scratch))
            };
            bus.reserve_ids(scratch.next_id);
            let ok = bus.execute(cmd, origins[drng.below(5) as usize]).is_ok();
            if let Some(k) = k {
                danced[k][usize::from(!ok)] += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        danced[..DANCE_KINDS - 1].iter().all(|k| k[0] > 0) && danced[DANCE_KINDS - 1][1] > 0,
        "round 35's dancer commands never applied or never refused: {danced:?}"
    );
}

/// Kinds of [`round35_dancer_command`]: 0 a track made a dancer, 1 React to a strip or the
/// master, 2 stop reacting, 3 its character, 4 its move, 5 a key it does not have (refused).
const DANCE_KINDS: usize = 6;

/// A dancer's command on a random track: made one, told to react (a follower made or
/// retuned and `react` set, one step) or to stop, its character or its move set; or a key
/// it does not have (refused).
fn round35_dancer_command(rng: &mut Lcg, project: &mut Project) -> (usize, Command) {
    use cantus_core::inst::dancer;
    use cantus_core::modulator::Listen;
    let dancers: Vec<TrackId> = project
        .tracks
        .iter()
        .filter(|t| dancer::is_dancer(&t.instrument))
        .map(|t| t.id)
        .collect();
    let any = |rng: &mut Lcg, p: &Project| {
        p.tracks
            .get(rng.below(p.tracks.len() as u64) as usize)
            .map(|t| t.id)
            .unwrap_or(TrackId(u64::MAX - 3))
    };
    if dancers.is_empty() || rng.below(6) == 0 {
        let track = any(rng, project);
        return (
            0,
            Command::SetInstrument {
                track,
                spec: Box::new(InstrumentSpec::Native(NativeSpec::new(
                    InstrumentKind::Dancer,
                ))),
            },
        );
    }
    let track = dancers[rng.below(dancers.len() as u64) as usize];
    let strips: Vec<StripId> = project.strips.iter().map(|s| s.id).collect();
    let set = |key: &str, value: f32| Command::SetInstrumentValue {
        track,
        key: key.into(),
        value,
    };
    match rng.below(5) {
        0 | 1 => {
            let listen = match strips.get(rng.below(strips.len() as u64 + 1) as usize) {
                Some(s) => Listen::Strip(*s),
                None => Listen::Master,
            };
            let id = project.alloc_id();
            let depth = rng.f32(0.1, 1.0);
            let off = rng.below(3) == 0;
            let cmd = dancer::react_command(project, track, (!off).then_some(listen), depth, id);
            match cmd {
                Some(c) => (if off { 2 } else { 1 }, c),
                // Nothing would change: its move instead.
                None => (4, set("move", rng.below(17) as f32)),
            }
        }
        2 => (
            3,
            Command::SetInstrumentText {
                track,
                key: dancer::CHARACTER_KEY.into(),
                text: (rng.below(3) != 0).then(|| {
                    [
                        "builtin:songbird",
                        "builtin:default",
                        "file:Characters/x/x.json",
                    ][rng.below(3) as usize]
                        .to_string()
                }),
            },
        ),
        3 => (4, set("move", rng.below(17) as f32)),
        _ => (5, set("no.such.key", 1.0)),
    }
}

/// r36:mix — round 36 (ADR 0093): VCAs and who follows them, mixer snapshots, recalls (all,
/// named channels, safe ones), cues, from a stream of their own. The kind, and the command.
const MIX_KINDS: usize = 16;
fn round36_mix_command(rng: &mut Lcg, scratch: &mut Project) -> (usize, Command) {
    use cantus_core::mix_cmd::MixCommand as M;
    use cantus_core::mix_snap::{capture, MixCue, MixCueId, MixSnapId, MixSnapshot};
    let strips: Vec<StripId> = scratch.strips.iter().map(|s| s.id).collect();
    let vcas: Vec<StripId> = scratch
        .strips
        .iter()
        .filter(|s| s.kind == cantus_core::vca::StripKind::Vca)
        .map(|s| s.id)
        .collect();
    let any_strip = |rng: &mut Lcg| strips[rng.below(strips.len() as u64) as usize];
    let snaps: Vec<MixSnapId> = scratch.mix.snapshots.iter().map(|s| s.id).collect();
    let snap = |rng: &mut Lcg| {
        snaps
            .get(rng.below(snaps.len() as u64 + 1) as usize)
            .copied()
            .unwrap_or(MixSnapId(u64::MAX - 3))
    };
    match rng.below(MIX_KINDS as u64) {
        // One VCA at most: a desk with several would have the main stream's commands refused
        // (a VCA takes no output, send or insert) and starve its own count.
        0 if !vcas.is_empty() => (
            5,
            Command::Mix(M::SetRecallSafe {
                id: any_strip(rng),
                safe: false,
            }),
        ),
        0 => {
            let mut v = scratch.make_strip("VCA");
            v.kind = cantus_core::vca::StripKind::Vca;
            v.gain_db = -(rng.below(12) as f32);
            let index = rng.below(scratch.strips.len() as u64 + 1) as usize;
            (
                0,
                Command::InsertStrip {
                    index,
                    strip: Box::new(v),
                },
            )
        }
        1 => {
            // Mostly VCAs, sometimes a plain strip (refused) or itself (refused).
            let id = any_strip(rng);
            let n = rng.below(3) as usize;
            let list = (0..n)
                .map(|_| {
                    if !vcas.is_empty() && rng.below(6) != 0 {
                        vcas[rng.below(vcas.len() as u64) as usize]
                    } else {
                        any_strip(rng)
                    }
                })
                .collect();
            (1, Command::Mix(M::SetStripVcas { id, vcas: list }))
        }
        2 => {
            let g = scratch
                .strip_groups
                .get(rng.below(scratch.strip_groups.len() as u64 + 1) as usize)
                .map(|g| g.id)
                .unwrap_or(GroupId(u64::MAX - 3));
            let vca = (rng.below(4) != 0 && !vcas.is_empty())
                .then(|| vcas[rng.below(vcas.len() as u64) as usize]);
            // r41:fuzz-two — a VCA put back at a place of the list (the inverse of taking
            // one away, drawn for itself), from the same draws: a group of even id with no
            // VCA, at an index up to one past the end (refused).
            let len = scratch.mix.group_vcas.len();
            match vca {
                Some(vca) if g.0.is_multiple_of(2) && scratch.mix.group_vca(g).is_none() => (
                    2,
                    Command::Mix(M::InsertGroupVca {
                        index: (g.0 / 2) as usize % (len + 2),
                        id: g,
                        vca,
                    }),
                ),
                vca => (2, Command::Mix(M::SetGroupVca { id: g, vca })),
            }
        }
        3 => {
            let scope: Vec<StripId> = if rng.below(2) == 0 {
                Vec::new()
            } else {
                vec![any_strip(rng), any_strip(rng)]
            };
            let id = MixSnapId(scratch.alloc_id());
            let state = capture(scratch, &scope, rng.below(2) == 0);
            let index = rng.below(snaps.len() as u64 + 1) as usize;
            (
                3,
                Command::Mix(M::InsertSnapshot {
                    index,
                    snapshot: Box::new(MixSnapshot {
                        id,
                        name: format!("s{}", id.0),
                        state,
                    }),
                }),
            )
        }
        4 => {
            let scope = if rng.below(2) == 0 {
                Vec::new()
            } else {
                vec![any_strip(rng)]
            };
            (
                4,
                Command::Mix(M::Recall {
                    id: snap(rng),
                    scope,
                    master: rng.below(2) == 0,
                    include_safe: rng.below(2) == 0,
                }),
            )
        }
        5 => (
            5,
            Command::Mix(M::SetRecallSafe {
                id: any_strip(rng),
                safe: rng.below(2) == 0,
            }),
        ),
        6 => {
            let id = MixCueId(scratch.alloc_id());
            let cue = MixCue {
                id,
                at: Ticks::beats(rng.below(32) as i64),
                snapshot: snap(rng),
                scope: if rng.below(3) == 0 {
                    vec![any_strip(rng)]
                } else {
                    Vec::new()
                },
            };
            let index = rng.below(scratch.mix.cues.len() as u64 + 1) as usize;
            (6, Command::Mix(M::InsertCue { index, cue }))
        }
        7 => {
            let id = scratch
                .mix
                .cues
                .get(rng.below(scratch.mix.cues.len() as u64 + 1) as usize)
                .map(|c| c.id)
                .unwrap_or(MixCueId(u64::MAX - 3));
            (7, Command::Mix(M::RemoveCue { id }))
        }
        8 => (8, Command::Mix(M::RemoveSnapshot { id: snap(rng) })),
        9 => (
            9,
            Command::Mix(M::RenameSnapshot {
                id: snap(rng),
                name: format!("n{}", rng.below(99)),
            }),
        ),
        10 => (
            10,
            Command::Mix(M::UpdateSnapshot {
                id: snap(rng),
                state: Box::new(capture(scratch, &[], true)),
            }),
        ),
        11 => {
            let state = scratch
                .mix
                .snapshots
                .first()
                .map(|s| s.state.clone())
                .unwrap_or_default();
            (
                11,
                Command::Mix(M::Apply {
                    state: Box::new(state),
                }),
            )
        }
        12 => {
            // A VCA's mute: its members' mute (the edit lock reads it).
            let id = vcas.first().copied().unwrap_or_else(|| any_strip(rng));
            (
                12,
                Command::SetStripMute {
                    id,
                    muted: rng.below(2) == 0,
                },
            )
        }
        14 => {
            // A cue moved to another bar (or onto another snapshot); refused for a cue that
            // is not there.
            let cue = match scratch
                .mix
                .cues
                .get(rng.below(scratch.mix.cues.len() as u64 + 1) as usize)
            {
                Some(c) => MixCue {
                    at: Ticks::beats(rng.below(32) as i64),
                    snapshot: if rng.below(2) == 0 {
                        c.snapshot
                    } else {
                        snap(rng)
                    },
                    ..c.clone()
                },
                None => MixCue {
                    id: MixCueId(u64::MAX - 5),
                    at: Ticks::ZERO,
                    snapshot: snap(rng),
                    scope: Vec::new(),
                },
            };
            (14, Command::Mix(M::SetCue { cue }))
        }
        15 => {
            // Strips (VCAs among them) in and out of groups that follow VCAs (review 1, item 2).
            if scratch.strip_groups.is_empty() || rng.below(4) == 0 {
                let g = StripGroup {
                    id: GroupId(scratch.alloc_id()),
                    name: "g".into(),
                    color: Color::PALETTE[0],
                    collapsed: false,
                };
                let index = scratch.strip_groups.len();
                (
                    15,
                    Command::InsertStripGroup {
                        index,
                        group: Box::new(g),
                    },
                )
            } else {
                let groups: Vec<GroupId> = scratch.strip_groups.iter().map(|g| g.id).collect();
                let group = groups
                    .get(rng.below(groups.len() as u64 + 1) as usize)
                    .copied();
                let id = if !vcas.is_empty() && rng.below(2) == 0 {
                    vcas[rng.below(vcas.len() as u64) as usize]
                } else {
                    any_strip(rng)
                };
                (15, Command::SetStripGroup { id, group })
            }
        }
        _ => (
            13,
            Command::Mix(M::SetSoloSafe {
                id: any_strip(rng),
                safe: rng.below(2) == 0,
            }),
        ),
    }
}

// r36:ara — round 36 (ADR 0097): bind an audio clip to an ARA plug-in (with or without an
// archive), let one go, or bind what may not be bound (a note clip, a clip not there).
fn round36_ara_command(rng: &mut Lcg, project: &Project) -> (usize, Command) {
    use cantus_core::ara::{AraArchive, AraClip, AraPlugin};
    let clips: Vec<(TrackId, ClipId, bool)> = project
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter().map(move |c| (t.id, c.id, c.audio.is_some())))
        .collect();
    let audio: Vec<_> = clips.iter().filter(|c| c.2).collect();
    let notes: Vec<_> = clips.iter().filter(|c| !c.2).collect();
    let plugin = AraPlugin {
        id: format!("{:032X}", 1 + rng.below(3)),
        name: "Fuzz ARA".into(),
        vendor: "Cantus Tests".into(),
        path: "fuzz.vst3".into(),
        factory_id: "org.cantus.fuzz".into(),
    };
    let linked: Vec<(TrackId, ClipId)> = project
        .tracks
        .iter()
        .flat_map(|t| {
            t.clips
                .iter()
                .filter(|c| c.audio.is_some() && c.link.is_some())
                .map(move |c| (t.id, c.id))
        })
        .collect();
    let archive = |rng: &mut Lcg, tag: u64| AraArchive {
        document_archive_id: "org.cantus.fuzz.doc".into(),
        source_id: "s".into(),
        modification_id: format!("m{tag}"),
        data: PluginState::new(vec![rng.below(256) as u8; 1 + rng.below(6) as usize]),
    };
    match (rng.below(5), audio.is_empty()) {
        // The plug-in's state of a clip (refused on one that is not bound).
        (3, false) => {
            let &&(track, clip, _) = &audio[rng.below(audio.len() as u64) as usize];
            let a = (rng.below(3) != 0).then(|| archive(rng, clip.0));
            (
                3,
                Command::SetClipAraState {
                    track,
                    clip,
                    archive: a,
                },
            )
        }
        // A linked clip bound with an archive of its own: the group's other clips keep theirs.
        (4, false) if !linked.is_empty() => {
            let (track, clip) = linked[rng.below(linked.len() as u64) as usize];
            let mut ara = AraClip::new(plugin);
            ara.archive = Some(archive(rng, clip.0));
            (
                4,
                Command::SetClipAra {
                    track,
                    clip,
                    ara: Some(Box::new(ara)),
                },
            )
        }
        (0, false) => {
            let &&(track, clip, _) = &audio[rng.below(audio.len() as u64) as usize];
            let mut ara = AraClip::new(plugin);
            if rng.below(2) == 0 {
                ara.archive = Some(AraArchive {
                    document_archive_id: "org.cantus.fuzz.doc".into(),
                    source_id: "s".into(),
                    modification_id: format!("m{}", rng.below(9)),
                    data: PluginState::new(vec![rng.below(256) as u8; rng.below(6) as usize]),
                });
            }
            (
                0,
                Command::SetClipAra {
                    track,
                    clip,
                    ara: Some(Box::new(ara)),
                },
            )
        }
        (1, false) => {
            let &&(track, clip, _) = &audio[rng.below(audio.len() as u64) as usize];
            (
                1,
                Command::SetClipAra {
                    track,
                    clip,
                    ara: None,
                },
            )
        }
        _ => {
            let (track, clip) = match notes.first() {
                Some(&&(t, c, _)) if rng.below(2) == 0 => (t, c),
                _ => (
                    project.tracks.first().map_or(TrackId(u64::MAX), |t| t.id),
                    ClipId(u64::MAX - 3),
                ),
            };
            (
                2,
                Command::SetClipAra {
                    track,
                    clip,
                    ara: Some(Box::new(AraClip::new(plugin))),
                },
            )
        }
    }
}

// r36:external - round 36 (ADR 0094): external units added, removed, changed and measured
// among every other edit, and one that is not valid (refused).

/// Kinds of [`round36_external_command`]: 0 add, 1 remove, 2 set, 3 latency, 4 refused (an
/// invalid unit).
const EXTERNAL_KINDS: usize = 5;

fn round36_external_command(rng: &mut Lcg, project: &mut Project) -> (usize, Command) {
    use cantus_core::external_unit::{Measured, MidiRoute, Pair};
    let tracks: Vec<TrackId> = project.tracks.iter().map(|t| t.id).collect();
    let units = project.external_units.clone();
    let route = |rng: &mut Lcg| MidiRoute {
        port: format!("Port{}", rng.below(3)),
        ordinal: rng.below(2) as u8,
        channel: rng.below(16) as u8,
    };
    match rng.below(5) {
        0 if !tracks.is_empty() => {
            let track = tracks[rng.below(tracks.len() as u64) as usize];
            let id = project.new_external_unit_id();
            let u = if rng.below(2) == 0 {
                ExternalUnit::instrument(id, track, route(rng), Pair::stereo(rng.below(8) as u16))
            } else {
                ExternalUnit::effect(
                    id,
                    track,
                    Pair::stereo(2 + rng.below(6) as u16),
                    Pair::stereo(rng.below(8) as u16),
                )
            };
            (
                0,
                Command::InsertExternalUnit {
                    index: rng.below(units.len() as u64 + 1) as usize,
                    unit: Box::new(u),
                },
            )
        }
        1 if !units.is_empty() => (
            1,
            Command::RemoveExternalUnit {
                id: units[rng.below(units.len() as u64) as usize].id,
            },
        ),
        2 if !units.is_empty() => {
            let mut u = units[rng.below(units.len() as u64) as usize].clone();
            u.trim_ms = rng.below(1000) as f32 - 500.0;
            u.return_db = rng.below(60) as f32 - 30.0;
            u.enabled = rng.below(4) != 0;
            u.mts = rng.below(2) == 0; // r42:tuning — the MTS switch
            (2, Command::SetExternalUnit { unit: Box::new(u) })
        }
        3 if !units.is_empty() => (
            3,
            Command::SetExternalLatency {
                id: units[rng.below(units.len() as u64) as usize].id,
                latency: (rng.below(5) != 0)
                    .then(|| Measured::bare(rng.below(20_000) as u32, 48_000, 30.0)),
            },
        ),
        _ => {
            let id = project.new_external_unit_id();
            (
                4,
                Command::InsertExternalUnit {
                    index: 0,
                    unit: Box::new(ExternalUnit {
                        trim_ms: f32::NAN,
                        ..ExternalUnit::effect(id, TrackId(u64::MAX), Pair::mono(2), Pair::mono(0))
                    }),
                },
            )
        }
    }
}

// r37:drums — round 37 (ADR 0100): a kit split to strips, merged back, a pad's output.
const PADOUT_KINDS: usize = 9; // r37:fixes — 8: a kit routed

/// The kind and the command: 0 a kit put on a track, 1 *Split to strips*, 2 *Merge back*,
/// 3 a pad sent to a strip (or to one that is not there: refused), 4 a pad back on the kit,
/// 5 an insert added to a pad's chain (the chain made with the first), 6 one taken out (the
/// last takes the chain), 7 a strip's own pan law (on one that is not there: refused).
/// 8 a kit routed to another strip or the master (its chains and pad strips follow it in
/// the same step — round 37's review, item 1).
/// A kit that cannot be split or merged gives a pad's output instead (the same kinds).
fn round37_padout_command(rng: &mut Lcg, project: &mut Project) -> (usize, Command) {
    let kits: Vec<TrackId> = project
        .tracks
        .iter()
        .filter(|t| t.instrument.pulsus().is_some())
        .map(|t| t.id)
        .collect();
    let any_track = |rng: &mut Lcg, p: &Project| {
        (!p.tracks.is_empty()).then(|| p.tracks[rng.below(p.tracks.len() as u64) as usize].id)
    };
    let kind = if kits.is_empty() {
        0
    } else {
        rng.below(PADOUT_KINDS as u64) as usize
    };
    let kit = kits
        .get(rng.below(kits.len().max(1) as u64) as usize)
        .copied();
    match (kind, kit) {
        (1, Some(t)) => {
            let view = project.clone();
            match cantus_core::padout::split_with(&view, t, |n| project.make_strip(n)) {
                Ok(cmd) => (1, cmd),
                Err(_) => (1, pad_output(rng, project, t, None)),
            }
        }
        (2, Some(t)) => match cantus_core::padout::merge(project, t) {
            Ok(cmd) => (2, cmd),
            Err(_) => (2, pad_output(rng, project, t, None)),
        },
        (3, Some(t)) => {
            let to = if rng.below(4) == 0 || project.strips.is_empty() {
                StripId(9_000_000 + rng.below(100))
            } else {
                project.strips[rng.below(project.strips.len() as u64) as usize].id
            };
            (3, pad_output(rng, project, t, Some(to)))
        }
        (4, Some(t)) => (4, pad_output(rng, project, t, None)),
        // r37:fixes
        (8, Some(t)) => {
            let audio: Vec<StripId> = project
                .strips
                .iter()
                .filter(|s| s.kind == cantus_core::vca::StripKind::Audio)
                .map(|s| s.id)
                .collect();
            let to = if audio.is_empty() || rng.below(4) == 0 {
                None
            } else {
                Some(audio[rng.below(audio.len() as u64) as usize])
            };
            (8, Command::SetTrackStrip { id: t, strip: to })
        }
        (5, Some(t)) => {
            let view = project.clone();
            let pads: Vec<PadId> = view
                .track(t)
                .and_then(|x| x.instrument.pulsus())
                .map(|k| k.pads.iter().map(|p| p.id).collect())
                .unwrap_or_default();
            let pad = pads[rng.below(pads.len().max(1) as u64) as usize % pads.len().max(1)];
            let kind =
                [EffectKind::Eq, EffectKind::Compressor, EffectKind::Delay][rng.below(3) as usize];
            let slot = project.make_effect(kind);
            match cantus_core::padout::chain_add(&view, t, pad, slot, |n| project.make_strip(n)) {
                Ok(cmd) => (5, cmd),
                Err(_) => (5, pad_output(rng, project, t, None)),
            }
        }
        (7, Some(_)) => {
            let laws = [
                None,
                Some(PanLaw::ZeroDb),
                Some(PanLaw::Minus3dB),
                Some(PanLaw::Minus6dB),
            ];
            let law = laws[rng.below(4) as usize];
            let id = if project.strips.is_empty() || rng.below(5) == 0 {
                StripId(9_100_000)
            } else {
                project.strips[rng.below(project.strips.len() as u64) as usize].id
            };
            (7, Command::SetStripPanLaw { id, law })
        }
        (6, Some(t)) => {
            let found = project
                .track(t)
                .and_then(|x| x.instrument.pulsus())
                .and_then(|k| {
                    k.pads.iter().find_map(|p| {
                        cantus_core::padout::chain_effects(project, p)
                            .first()
                            .map(|e| (p.id, e.id))
                    })
                });
            match found {
                Some((pad, effect)) => {
                    match cantus_core::padout::chain_remove(project, t, pad, effect) {
                        Ok(cmd) => (6, cmd),
                        Err(_) => (6, pad_output(rng, project, t, None)),
                    }
                }
                None => (6, pad_output(rng, project, t, None)),
            }
        }
        _ => match any_track(rng, project) {
            Some(track) => {
                // The seven-pad kit: seven strips at a split, not fourteen.
                let kit = PulsusParams::default();
                (
                    0,
                    Command::SetInstrument {
                        track,
                        spec: Box::new(InstrumentSpec::Pulsus(kit)),
                    },
                )
            }
            None => (
                0,
                Command::InsertTrack {
                    index: 0,
                    track: Box::new({
                        let mut t = project.make_track("Kit");
                        t.instrument = InstrumentSpec::Pulsus(PulsusParams::default());
                        t
                    }),
                },
            ),
        },
    }
}

/// One pad of `track`'s kit to `output`.
fn pad_output(
    rng: &mut Lcg,
    project: &Project,
    track: TrackId,
    output: Option<StripId>,
) -> Command {
    let pads: Vec<PadId> = project
        .track(track)
        .and_then(|t| t.instrument.pulsus())
        .map(|k| k.pads.iter().map(|p| p.id).collect())
        .unwrap_or_default();
    let pad = pads
        .get(rng.below(pads.len().max(1) as u64) as usize)
        .copied()
        .unwrap_or(PadId(1));
    Command::SetPadOutput { track, pad, output }
}

// r37:scene — round 37 (ADR 0104): Chorda's look, from a stream of its own, so the main
// test's projects (and every kind's coverage counted on them) stay the ones they were.
/// A Chorda's look (`lrng`, a stream of its own) among the general generator's commands:
/// undo all restores the start, redo all the end; each kind applied, the refusal refused.
#[test]
fn a_chordas_look_undoes_and_redoes_among_the_others() {
    let origins = [
        Origin::User,
        Origin::Script,
        Origin::Ai,
        Origin::Mcp,
        Origin::System,
    ];
    let mut looked = [[0usize; 2]; LOOK_KINDS];
    for seed in 1..=60u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x3C6E_F372).wrapping_add(58));
        let mut lrng = Lcg(seed.wrapping_mul(0x1F2E_3D4B).wrapping_add(104));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..80 {
            let mut scratch = bus.project().clone();
            let (k, cmd) = if lrng.below(2) == 0 {
                let (k, c) = round37_look_command(&mut lrng, &mut scratch);
                (Some(k), c)
            } else {
                (None, random_command(&mut rng, &mut scratch))
            };
            bus.reserve_ids(scratch.next_id);
            let ok = bus.execute(cmd, origins[lrng.below(5) as usize]).is_ok();
            if let Some(k) = k {
                looked[k][usize::from(!ok)] += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        looked[..LOOK_KINDS - 1].iter().all(|k| k[0] > 0) && looked[LOOK_KINDS - 1][1] > 0,
        "round 37's look commands never applied or never refused: {looked:?}"
    );
}

/// Kinds of [`round37_look_command`]: 0 a track made a Chorda, 1 its body, 2 its finish,
/// 3 a look key cleared (back to the default), 4 a look key on an instrument that has none
/// (refused).
const LOOK_KINDS: usize = 5;

/// A Chorda's look on a random track: made a Chorda, its body or finish set (to a word this
/// build knows or one it does not), a key cleared; or the key on an organ (refused).
fn round37_look_command(rng: &mut Lcg, project: &mut Project) -> (usize, Command) {
    use cantus_core::inst::chorda_look::{Body, Finish, BODY_KEY, FINISH_KEY};
    let chordas: Vec<TrackId> = project
        .tracks
        .iter()
        .filter(|t| {
            t.instrument
                .native()
                .is_some_and(|n| n.kind == InstrumentKind::Chorda)
        })
        .map(|t| t.id)
        .collect();
    if chordas.is_empty() || rng.below(12) == 0 {
        let Some(track) = project.tracks.first().map(|t| t.id) else {
            let mut t = project.make_track("Piano");
            t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Chorda));
            return (
                0,
                Command::InsertTrack {
                    index: 0,
                    track: Box::new(t),
                },
            );
        };
        return (
            0,
            Command::SetInstrument {
                track,
                spec: Box::new(InstrumentSpec::Native(NativeSpec::new(
                    InstrumentKind::Chorda,
                ))),
            },
        );
    }
    let track = chordas[rng.below(chordas.len() as u64) as usize];
    let text = |key: &str, text: Option<String>| Command::SetInstrumentText {
        track,
        key: key.into(),
        text,
    };
    match rng.below(5) {
        0 | 1 => {
            let words: Vec<&str> = Body::ALL
                .iter()
                .map(|b| b.key())
                .chain(["harpsichord"])
                .collect();
            let w = words[rng.below(words.len() as u64) as usize];
            (1, text(BODY_KEY, Some(w.to_string())))
        }
        2 => {
            let w = Finish::ALL[rng.below(Finish::ALL.len() as u64) as usize].key();
            (2, text(FINISH_KEY, Some(w.to_string())))
        }
        3 => (
            3,
            text(
                if rng.below(2) == 0 {
                    BODY_KEY
                } else {
                    FINISH_KEY
                },
                None,
            ),
        ),
        _ => {
            let organ = project.tracks.iter().find(|t| {
                t.instrument
                    .native()
                    .is_some_and(|n| n.kind != InstrumentKind::Chorda)
            });
            match organ {
                Some(t) => (
                    4,
                    Command::SetInstrumentText {
                        track: t.id,
                        key: BODY_KEY.into(),
                        text: Some("upright".into()),
                    },
                ),
                // No other native instrument: a key Chorda does not hold (refused too).
                None => (4, text("look.colour", Some("red".into()))),
            }
        }
    }
}

/// r39:arrange — round 39 (ADR 0113): sections, folders, lane modes and a track's own icon,
/// from a stream of their own among the others.
#[test]
fn the_arrangements_structure_undoes_and_redoes_among_the_others() {
    let origins = [
        Origin::User,
        Origin::Script,
        Origin::Ai,
        Origin::Mcp,
        Origin::System,
    ];
    let mut arranged = [[0usize; 2]; ARRANGE_KINDS];
    for seed in 1..=60u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x3C6E_F372).wrapping_add(61));
        let mut arng = Lcg(seed.wrapping_mul(0x5DEE_CE66).wrapping_add(113));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..80 {
            let mut scratch = bus.project().clone();
            let (k, cmd) = if arng.below(2) == 0 {
                let (k, c) = round39_arrange_command(&mut arng, &mut scratch);
                (Some(k), c)
            } else {
                (None, random_command(&mut rng, &mut scratch))
            };
            bus.reserve_ids(scratch.next_id);
            let ok = bus.execute(cmd, origins[arng.below(5) as usize]).is_ok();
            if let Some(k) = k {
                arranged[k][usize::from(!ok)] += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        arranged[..ARRANGE_KINDS - 1].iter().all(|k| k[0] > 0)
            && arranged[ARRANGE_KINDS - 1][1] > 0,
        "the arrangement's commands never applied or never refused: {arranged:?}"
    );
}

/// Kinds of [`round39_arrange_command`]: 0 a section added, 1 a section set (resized,
/// renamed), 2 a section removed, 3 a folder added, 4 a folder set (opened, closed,
/// renamed), 5 a track put in or out of a folder, 6 a folder emptied and removed (one
/// batch), 7 a lane's mode, 8 a track's own icon, 9 refused (an overlap, a folder not there,
/// a bad icon id, a folder that still holds tracks).
const ARRANGE_KINDS: usize = 10;

fn round39_arrange_command(rng: &mut Lcg, project: &mut Project) -> (usize, Command) {
    use cantus_core::arrange::ArrangeCommand as A;
    let bar = Ticks::beats(4).0;
    let a = Command::Arrange;
    let track = |rng: &mut Lcg, p: &Project| {
        p.tracks
            .get(rng.below(p.tracks.len() as u64 + 1) as usize)
            .map(|t| t.id)
    };
    match rng.below(10) {
        0 => {
            // After the last section: never overlaps.
            let end = project
                .sections
                .iter()
                .map(|s| s.end().0)
                .max()
                .unwrap_or(0);
            let section = Section {
                id: SectionId(project.alloc_id()),
                start: Ticks(end + bar * rng.below(3) as i64),
                length: Ticks(bar * (1 + rng.below(8) as i64)),
                name: format!("S{}", rng.below(9)),
                color: (rng.below(2) == 0).then_some(Color::PALETTE[0]),
            };
            let index = rng.below(project.sections.len() as u64 + 1) as usize;
            (0, a(A::InsertSection { index, section }))
        }
        1 if !project.sections.is_empty() => {
            let i = rng.below(project.sections.len() as u64) as usize;
            let mut s = project.sections[i].clone();
            // Shorter, renamed: always inside its old span.
            s.length = Ticks((s.length.0 / 2).max(1));
            s.name = format!("R{}", rng.below(9));
            (1, a(A::SetSection { section: s }))
        }
        2 if !project.sections.is_empty() => {
            let i = rng.below(project.sections.len() as u64) as usize;
            let id = project.sections[i].id;
            (2, a(A::RemoveSection { id }))
        }
        3 => {
            let folder = TrackFolder {
                id: FolderId(project.alloc_id()),
                name: format!("F{}", rng.below(9)),
                color: Color::PALETTE[rng.below(4) as usize],
                open: rng.below(2) == 0,
            };
            let index = rng.below(project.folders.len() as u64 + 1) as usize;
            (3, a(A::InsertFolder { index, folder }))
        }
        4 if !project.folders.is_empty() => {
            let i = rng.below(project.folders.len() as u64) as usize;
            let mut f = project.folders[i].clone();
            f.open = !f.open;
            f.name = format!("G{}", rng.below(9));
            (4, a(A::SetFolder { folder: f }))
        }
        5 if !project.folders.is_empty() && !project.tracks.is_empty() => {
            let t = project.tracks[rng.below(project.tracks.len() as u64) as usize].id;
            let folder = (rng.below(3) != 0)
                .then(|| project.folders[rng.below(project.folders.len() as u64) as usize].id);
            (5, a(A::SetTrackFolder { track: t, folder }))
        }
        6 if !project.folders.is_empty() => {
            let id = project.folders[rng.below(project.folders.len() as u64) as usize].id;
            let mut commands: Vec<Command> = project
                .tracks
                .iter()
                .filter(|t| t.folder == Some(id))
                .map(|t| {
                    a(A::SetTrackFolder {
                        track: t.id,
                        folder: None,
                    })
                })
                .collect();
            commands.push(a(A::RemoveFolder { id }));
            (
                6,
                Command::Batch {
                    label_key: "cmd.arrange.remove_folder".into(),
                    commands,
                },
            )
        }
        7 if !project.tracks.is_empty() => {
            let t = project.tracks[rng.below(project.tracks.len() as u64) as usize].id;
            let target = if rng.below(2) == 0 {
                AutoTarget::TrackGain(t)
            } else {
                AutoTarget::TrackPan(t)
            };
            let mode = AutoMode::ALL.get(rng.below(5) as usize).copied();
            (
                7,
                a(A::SetLaneMode {
                    track: t,
                    target,
                    mode,
                }),
            )
        }
        8 if !project.tracks.is_empty() => {
            let t = project.tracks[rng.below(project.tracks.len() as u64) as usize].id;
            let glyph = ["kick", "vocal", "guitar-electric"]
                .get(rng.below(4) as usize)
                .map(|g| g.to_string());
            (8, a(A::SetTrackGlyph { track: t, glyph }))
        }
        _ => match rng.below(4) {
            0 if !project.sections.is_empty() => {
                // Over the first section: refused.
                let s = project.sections[0].clone();
                let section = Section {
                    id: SectionId(project.alloc_id()),
                    start: s.start,
                    length: s.length,
                    name: "X".into(),
                    color: None,
                };
                (9, a(A::InsertSection { index: 0, section }))
            }
            1 => match track(rng, project) {
                Some(t) => (
                    9,
                    a(A::SetTrackGlyph {
                        track: t,
                        glyph: Some("No Such Icon".into()),
                    }),
                ),
                None => (
                    9,
                    a(A::RemoveFolder {
                        id: FolderId(u64::MAX - 1),
                    }),
                ),
            },
            2 => match project.tracks.iter().find_map(|t| t.folder) {
                Some(id) => (9, a(A::RemoveFolder { id })),
                None => (
                    9,
                    a(A::RemoveSection {
                        id: SectionId(u64::MAX - 2),
                    }),
                ),
            },
            _ => match track(rng, project) {
                Some(t) => (
                    9,
                    a(A::SetTrackFolder {
                        track: t,
                        folder: Some(FolderId(u64::MAX - 3)),
                    }),
                ),
                None => (
                    9,
                    a(A::RemoveSection {
                        id: SectionId(u64::MAX - 4),
                    }),
                ),
            },
        },
    }
}

// r40:ripple — round 40 (ADR 0116): insert time, delete time and the four section drags,
// built on the song as it stands, from a stream of their own among the others; and an edit
// built on a stale song (a clip the bus never had), refused whole.
#[test]
fn time_edits_and_section_drags_undo_and_redo_among_the_others() {
    let origins = [
        Origin::User,
        Origin::Script,
        Origin::Ai,
        Origin::Mcp,
        Origin::System,
    ];
    let mut kinds = [[0usize; 2]; RIPPLE_KINDS];
    let mut over_cues = 0usize; // r40:fix-d — time edits applied to a song with cues (R2-B2)
    for seed in 1..=60u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x7A3B_9C1D).wrapping_add(17));
        let mut prng = Lcg(seed.wrapping_mul(0x1F2E_3D4C).wrapping_add(331));
        let mut xrng = Lcg(seed.wrapping_mul(0x5D1C_77E3).wrapping_add(907)); // r40:fix-d
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..80 {
            // r40:fix-d — snapshots and cues among them (R2-B2: the time edits keep each
            // piece of music's scene with cues of their own).
            if xrng.below(3) == 0 {
                let mut scratch = bus.project().clone();
                let (_, cmd) = round36_mix_command(&mut xrng, &mut scratch);
                bus.reserve_ids(scratch.next_id);
                let _ = bus.execute(cmd, Origin::User);
            }
            let mut scratch = bus.project().clone();
            let (k, cmd) = if prng.below(3) == 0 {
                match round40_ripple_command(&mut prng, &mut scratch) {
                    Some((k, c)) => (Some(k), c),
                    None => continue,
                }
            } else {
                (None, random_command(&mut rng, &mut scratch))
            };
            bus.reserve_ids(scratch.next_id);
            let cued = !bus.project().mix.cues.is_empty(); // r40:fix-d
            let ok = bus.execute(cmd, origins[prng.below(5) as usize]).is_ok();
            if let Some(k) = k {
                kinds[k][usize::from(!ok)] += 1;
                over_cues += usize::from(ok && cued); // r40:fix-d
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        kinds[..RIPPLE_KINDS - 1].iter().all(|k| k[0] > 0) && kinds[RIPPLE_KINDS - 1][1] > 0,
        "the time edits never applied or the stale one was never refused: {kinds:?}"
    );
    assert!(
        over_cues > 20,
        "r40:fix-d: time edits over cues {over_cues}"
    );
}

/// Kinds of [`round40_ripple_command`]: 0 insert time, 1 delete time, 2 a section's bars
/// moved, 3 copied, 4 moved in, 5 copied in, 6 a clip deleted in the ripple mode *This
/// track*, 7 a clip moved in *Every track* (review mid-round 40, B-4), 8 refused (built on a
/// stale song).
const RIPPLE_KINDS: usize = 9;

fn round40_ripple_command(rng: &mut Lcg, project: &mut Project) -> Option<(usize, Command)> {
    use cantus_core::ripple::{delete_time, insert_time};
    use cantus_core::ripple_bars::{move_bars, Landing};
    use cantus_core::ripple_mode::{rippled, Follow, RippleMode};
    let beat = Ticks::beats(1).0;
    let a = Ticks(rng.below(32) as i64 * beat);
    let b = a + Ticks((1 + rng.below(16) as i64) * beat);
    let dest = Ticks(rng.below(40) as i64 * beat);
    let k = rng.below(RIPPLE_KINDS as u64) as usize;
    let cmd = with_ids(project, |p, ids| match k {
        0 => insert_time(p, a, b - a, ids),
        1 => delete_time(p, a, b, ids),
        2..=5 => {
            let how = Landing {
                copy: k == 3 || k == 5,
                insert: k >= 4,
            };
            move_bars(p, a, b, dest, how, ids)
        }
        6 | 7 => {
            // A clip of a random track deleted (what follows closes its gap) or moved on by
            // a few beats (what follows goes with it), as the arrangement's gestures do.
            let with: Vec<&Track> = p.tracks.iter().filter(|t| !t.clips.is_empty()).collect();
            let t = *with.get(rng.below(with.len().max(1) as u64) as usize)?;
            let c = &t.clips[rng.below(t.clips.len() as u64) as usize];
            let (gesture, follow) = if k == 6 {
                let gesture = vec![Command::RemoveClip {
                    track: t.id,
                    clip: c.id,
                }];
                let follow = Follow {
                    track: t.id,
                    at: c.end(),
                    delta: -c.length,
                    exclude: Vec::new(),
                };
                (gesture, follow)
            } else {
                let by = Ticks((1 + rng.below(8) as i64) * beat);
                let gesture = vec![Command::SetClipBounds {
                    track: t.id,
                    clip: c.id,
                    start: c.start + by,
                    length: c.length,
                }];
                let follow = Follow {
                    track: t.id,
                    at: c.start,
                    delta: by,
                    exclude: vec![c.id],
                };
                (gesture, follow)
            };
            let mode = if k == 6 {
                RippleMode::Track
            } else {
                RippleMode::All
            };
            rippled(p, gesture, "cmd.ripple", mode, &[follow], ids)
        }
        _ => {
            // A clip the bus never had, inside the range: the batch's removal of it fails
            // and the whole edit is refused, nothing of it left behind.
            let mut stale = p.clone();
            let t = stale.tracks.first()?.id;
            let mut c = stale.make_clip("stale", a, b - a);
            c.id = ClipId(u64::MAX - 7);
            stale.track_mut(t)?.clips.push(c);
            delete_time(&stale, a, b, ids)
        }
    })?;
    Some((k, cmd))
}

// r40:pads — round 40 (ADR 0117): a pad's own mixer track chosen from the rack's well — to
// a strip of the desk, back on the kit, a chained pad moved with its chain — from a stream
// of its own among the others; and a choice built on a strip the bus never had, refused.
#[test]
fn a_pads_own_track_undoes_and_redoes_among_the_others() {
    let origins = [
        Origin::User,
        Origin::Script,
        Origin::Ai,
        Origin::Mcp,
        Origin::System,
    ];
    let mut kinds = [[0usize; 2]; PAD_TRACK_KINDS];
    for seed in 1..=60u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x2F6B_1D3C).wrapping_add(29));
        let mut prng = Lcg(seed.wrapping_mul(0x51AB_C0DE).wrapping_add(401));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..80 {
            let mut scratch = bus.project().clone();
            let (k, cmd) = if prng.below(2) == 0 {
                match round40_pad_track_command(&mut prng, &mut scratch) {
                    Some((k, c)) => (Some(k), c),
                    None => continue,
                }
            } else {
                (None, random_command(&mut rng, &mut scratch))
            };
            bus.reserve_ids(scratch.next_id);
            let ok = bus.execute(cmd, origins[prng.below(5) as usize]).is_ok();
            if let Some(k) = k {
                kinds[k][usize::from(!ok)] += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        kinds[..PAD_TRACK_KINDS - 1].iter().all(|k| k[0] > 0) && kinds[PAD_TRACK_KINDS - 1][1] > 0,
        "a pad's track never applied or the stale one was never refused: {kinds:?}"
    );
}

/// Kinds of [`round40_pad_track_command`]: 0 a kit put on a track, 1 a pad to a strip of
/// the desk, 2 a pad back on the kit, 3 a pad's chain made (an EQ), 4 a track's record tap
/// (ADR 0118), 5 refused (a strip the bus never had).
const PAD_TRACK_KINDS: usize = 6;

fn round40_pad_track_command(rng: &mut Lcg, project: &mut Project) -> Option<(usize, Command)> {
    use cantus_core::padout::{can_carry_pad, chain_add, set_pad_track};
    let kits: Vec<TrackId> = project
        .tracks
        .iter()
        .filter(|t| t.instrument.pulsus().is_some())
        .map(|t| t.id)
        .collect();
    let k = if kits.is_empty() {
        0
    } else {
        rng.below(PAD_TRACK_KINDS as u64) as usize
    };
    if k == 0 {
        let cmd = match project.tracks.first().map(|t| t.id) {
            Some(track) if rng.below(2) == 0 => Command::SetInstrument {
                track,
                spec: Box::new(InstrumentSpec::Pulsus(PulsusParams::default())),
            },
            _ => Command::InsertTrack {
                index: 0,
                track: Box::new({
                    let mut t = project.make_track("Kit");
                    t.instrument = InstrumentSpec::Pulsus(PulsusParams::default());
                    t
                }),
            },
        };
        return Some((0, cmd));
    }
    if k == 4 {
        // Where a track's takes are tapped: before or after its inserts.
        let t = project.tracks[rng.below(project.tracks.len() as u64) as usize].id;
        let tap = RecordTap::ALL[rng.below(2) as usize];
        return Some((4, Command::SetTrackRecordTap { id: t, tap }));
    }
    let t = kits[rng.below(kits.len() as u64) as usize];
    let pads: Vec<PadId> = project
        .track(t)?
        .instrument
        .pulsus()?
        .pads
        .iter()
        .map(|p| p.id)
        .collect();
    let pad = *pads.get(rng.below(pads.len().max(1) as u64) as usize)?;
    let strips: Vec<StripId> = project
        .strips
        .iter()
        .filter(|s| can_carry_pad(project, s.id))
        .map(|s| s.id)
        .collect();
    let cmd = match k {
        1 => {
            let to = *strips.get(rng.below(strips.len().max(1) as u64) as usize)?;
            set_pad_track(project, t, pad, Some(to)).ok()?
        }
        2 => set_pad_track(project, t, pad, None).ok()?,
        3 => {
            let view = project.clone();
            let slot = project.make_effect(EffectKind::Eq);
            chain_add(&view, t, pad, slot, |n| project.make_strip(n)).ok()?
        }
        _ => {
            // A strip only this scratch copy has: the bus refuses the choice whole.
            let ghost = project.make_strip("ghost");
            let id = ghost.id;
            project.strips.push(ghost);
            set_pad_track(project, t, pad, Some(id)).ok()?
        }
    };
    Some((k, cmd))
}

// r40:p3 — round 40 phase 3 (ADR 0123): a native instrument's named output sent to a strip
// of the desk, back on Main, its mixer's level moved — from a stream of its own among the
// others; and a slot built on a strip the bus never had, refused. (`tymp-engine` adds the
// one-click plans, Tympanum's kit, bleed and mic commands, `chorda-src` the source switch,
// each as kinds of this stream or a stream of its own, marked.)
#[test]
fn a_named_output_undoes_and_redoes_among_the_others() {
    let origins = [
        Origin::User,
        Origin::Script,
        Origin::Ai,
        Origin::Mcp,
        Origin::System,
    ];
    let mut kinds = [[0usize; 2]; OUTPUT_KINDS];
    for seed in 1..=60u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x3C6E_F372).wrapping_add(31));
        let mut orng = Lcg(seed.wrapping_mul(0x7A1F_00D5).wrapping_add(613));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..80 {
            let mut scratch = bus.project().clone();
            let (k, cmd) = if orng.below(2) == 0 {
                match round40_output_command(&mut orng, &mut scratch) {
                    Some((k, c)) => (Some(k), c),
                    None => continue,
                }
            } else {
                (None, random_command(&mut rng, &mut scratch))
            };
            bus.reserve_ids(scratch.next_id);
            let ok = bus.execute(cmd, origins[orng.below(5) as usize]).is_ok();
            if let Some(k) = k {
                kinds[k][usize::from(!ok)] += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        kinds[..OUTPUT_KINDS - 1].iter().all(|k| k[0] > 0) && kinds[OUTPUT_KINDS - 1][1] > 0,
        "a named output never applied or the stale one was never refused: {kinds:?}"
    );
}

/// Kinds of [`round40_output_command`]: 0 a Chorda put on a track, 1 an output to a strip of
/// the desk, 2 an output back on Main, 3 an output's level in its mixer, 4 refused (a strip
/// the bus never had).
const OUTPUT_KINDS: usize = 5;

fn round40_output_command(rng: &mut Lcg, project: &mut Project) -> Option<(usize, Command)> {
    use cantus_core::inst_out::{key, set_route, OutputField, OutputId};
    let hosts: Vec<TrackId> = project
        .tracks
        .iter()
        .filter(|t| t.instrument.native().is_some_and(|n| n.kind.has_outputs()))
        .map(|t| t.id)
        .collect();
    let k = if hosts.is_empty() {
        0
    } else {
        rng.below(OUTPUT_KINDS as u64) as usize
    };
    let spec = || {
        Box::new(InstrumentSpec::Native(NativeSpec::new(
            InstrumentKind::Chorda,
        )))
    };
    if k == 0 {
        let cmd = match project.tracks.first().map(|t| t.id) {
            Some(track) if rng.below(2) == 0 => Command::SetInstrument {
                track,
                spec: spec(),
            },
            _ => Command::InsertTrack {
                index: 0,
                track: Box::new({
                    let mut t = project.make_track("Piano");
                    t.instrument = *spec();
                    t
                }),
            },
        };
        return Some((0, cmd));
    }
    let t = hosts[rng.below(hosts.len() as u64) as usize];
    let id = OutputId(rng.below(5) as u16);
    let strips: Vec<StripId> = project
        .strips
        .iter()
        .filter(|s| !project.is_vca(s.id))
        .map(|s| s.id)
        .collect();
    let cmd = match k {
        1 => {
            let to = *strips.get(rng.below(strips.len().max(1) as u64) as usize)?;
            set_route(project, t, id, Some(to)).ok()?
        }
        2 => set_route(project, t, id, None).ok()?,
        3 => Command::SetInstrumentValue {
            track: t,
            key: key(id, OutputField::Level),
            value: -(rng.below(24) as f32),
        },
        _ => {
            // A strip only this scratch copy has: the bus refuses the slot.
            let ghost = project.make_strip("ghost");
            let gid = ghost.id;
            project.strips.push(ghost);
            set_route(project, t, id, Some(gid)).ok()?
        }
    };
    Some((k, cmd))
}

// r40:chorda-src — Chorda's source switched (ADR 0125): to a recorded piano (its zones
// written under `rec.`, the outputs carried), back to the model or to Chorda 1, a recorded
// perspective's mix moved — from a stream of its own among the others; and the same source
// chosen again, refused. One undo step each, exactly undone and redone.
#[test]
fn chordas_source_switch_undoes_and_redoes_among_the_others() {
    let origins = [Origin::User, Origin::Script, Origin::Ai, Origin::Mcp];
    let mut kinds = [[0usize; 2]; SOURCE_KINDS];
    for seed in 1..=50u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x51ED_270B).wrapping_add(47));
        let mut orng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(907));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..80 {
            let mut scratch = bus.project().clone();
            let (k, cmd) = if orng.below(2) == 0 {
                match round40_source_command(&mut orng, &mut scratch) {
                    Some((k, c)) => (Some(k), c),
                    None => continue,
                }
            } else {
                (None, random_command(&mut rng, &mut scratch))
            };
            bus.reserve_ids(scratch.next_id);
            let ok = bus.execute(cmd, origins[orng.below(4) as usize]).is_ok();
            if let Some(k) = k {
                kinds[k][usize::from(!ok)] += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        kinds[..SOURCE_KINDS - 1].iter().all(|k| k[0] > 0),
        "a source command never applied: {kinds:?}"
    );
}

/// Kinds of [`round40_source_command`]: 0 a Chorda put on a track, 1 a recorded piano, 2 the
/// model (Chorda 2 or 1), 3 a perspective's level in its mixer, 4 the source it has.
const SOURCE_KINDS: usize = 5;

/// A small recorded piano: two perspectives and a noise, Exemplar's keys unprefixed.
fn recorded_zones(rng: &mut Lcg) -> NativeSpec {
    let mut z = NativeSpec::new(InstrumentKind::Sampler);
    let names = ["Close", "Room", "Releases"];
    for (m, name) in names.iter().enumerate() {
        z.set(&format!("g{m}.out"), [0.0, 1.0, 16.0][m]);
        z.set_text(&format!("g{m}.name"), Some(name.to_string()))
            .unwrap();
    }
    for n in 0..(3 + rng.below(4) as usize) {
        z.set_text(&format!("z{n}.sample"), Some(format!("C:/p/{n}.wav")))
            .unwrap();
        z.set(&format!("z{n}.group"), (n % 3) as f32);
        z.set(&format!("z{n}.lo"), 21.0 + n as f32 * 3.0);
    }
    z
}

fn round40_source_command(rng: &mut Lcg, project: &mut Project) -> Option<(usize, Command)> {
    use cantus_core::inst::chorda_source::{
        switch, switch_choice, ChordaSource, RecordedPiano, SourceChoice,
    };
    use cantus_core::inst_out::{key, OutputField, OutputId};
    let hosts: Vec<TrackId> = project
        .tracks
        .iter()
        .filter(|t| {
            t.instrument
                .native()
                .is_some_and(|n| n.kind == InstrumentKind::Chorda)
        })
        .map(|t| t.id)
        .collect();
    let k = if hosts.is_empty() {
        0
    } else {
        rng.below(SOURCE_KINDS as u64) as usize
    };
    if k == 0 {
        let spec = Box::new(InstrumentSpec::Native(NativeSpec::new(
            InstrumentKind::Chorda,
        )));
        let cmd = match project.tracks.first().map(|t| t.id) {
            Some(track) if rng.below(2) == 0 => Command::SetInstrument { track, spec },
            _ => Command::InsertTrack {
                index: 0,
                track: Box::new({
                    let mut t = project.make_track("Piano");
                    t.instrument = *spec;
                    t
                }),
            },
        };
        return Some((0, cmd));
    }
    let t = hosts[rng.below(hosts.len() as u64) as usize];
    let piano = ChordaSource::Recorded(RecordedPiano {
        pack: ["salamander-grand-piano", "bitklavier-grand"][rng.below(2) as usize].into(),
        instrument: "grand".into(),
    });
    let cmd = match k {
        1 => switch(project, t, &piano, Some(&recorded_zones(rng))).ok()?,
        2 => switch_choice(
            project,
            t,
            &SourceChoice::Model(1 + rng.below(2) as u8),
            None,
        )
        .ok()?,
        3 => Command::SetInstrumentValue {
            track: t,
            key: key(OutputId(rng.below(2) as u16), OutputField::Level),
            value: -(rng.below(24) as f32),
        },
        _ => {
            // The source it plays, chosen again: refused before it reaches the bus.
            let n = project.track(t)?.instrument.native()?;
            let now = cantus_core::inst::chorda_source::current_choice(n);
            assert!(
                switch_choice(project, t, &now, None).is_err()
                    || matches!(now, SourceChoice::Recorded(_))
            );
            return None;
        }
    };
    Some((k, cmd))
}

// r40:scene — round 40 phase 3 (ADR 0126 amended, schema 69): the scene's room look (room,
// floor, walls, rug) set and cleared on Chorda tracks among the general generator's commands
// (a stream of its own): undo all restores the start, redo all the end.
#[test]
fn a_scenes_room_look_undoes_and_redoes_among_the_others() {
    use cantus_core::inst::room_look::{Floor, RoomKind, Rug, Walls, KEYS};
    let mut applied = 0usize;
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(69));
        let mut lrng = Lcg(seed.wrapping_mul(0x5851_F42D).wrapping_add(169));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..60 {
            let mut scratch = bus.project().clone();
            let cmd = if lrng.below(2) == 0 {
                let chorda = scratch.tracks.iter().find(|t| {
                    t.instrument
                        .native()
                        .is_some_and(|n| n.kind == InstrumentKind::Chorda)
                });
                match chorda.map(|t| t.id) {
                    None => {
                        let mut t = scratch.make_track("Piano");
                        t.instrument =
                            InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Chorda));
                        Command::InsertTrack {
                            index: 0,
                            track: Box::new(t),
                        }
                    }
                    Some(track) => {
                        let key = KEYS[lrng.below(KEYS.len() as u64) as usize];
                        let words: Vec<&str> = match key {
                            "look.room" => RoomKind::ALL.iter().map(|w| w.key()).collect(),
                            "look.floor" => Floor::ALL.iter().map(|w| w.key()).collect(),
                            "look.walls" => Walls::ALL.iter().map(|w| w.key()).collect(),
                            _ => Rug::ALL.iter().map(|w| w.key()).collect(),
                        };
                        let text = (lrng.below(4) != 0)
                            .then(|| words[lrng.below(words.len() as u64) as usize].to_string());
                        Command::SetInstrumentText {
                            track,
                            key: key.into(),
                            text,
                        }
                    }
                }
            } else {
                random_command(&mut rng, &mut scratch)
            };
            bus.reserve_ids(scratch.next_id);
            if bus.execute(cmd, Origin::User).is_ok() {
                applied += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(applied > 0);
}

// ---- r40:tymp-engine — Tympanum's edits (ADR 0124) and the one-click output plans (ADR
// 0123 §4), each one step, among the other commands.

#[test]
fn tympanum_edits_and_output_plans_undo_and_redo_among_the_others() {
    use cantus_core::inst::tympanum::cmd::{change_kit, move_mic, set_bleed};
    use cantus_core::inst::tympanum::{KitRef, KIT_KEY};
    use cantus_core::inst::tympanum_kit as kitdef;
    use cantus_core::inst_out::{plan, OutputPlan};
    // A recorded kit the "loader" read: the studio kit's pieces, five of its mics.
    let pack = KitRef::Pack {
        pack: "undo-fuzz".into(),
        kit: "kit".into(),
    };
    if kitdef::recorded(&pack.text()).is_none() {
        let mut def = kitdef::modelled_kit("studio").unwrap();
        def.kit = pack.clone();
        def.mics.truncate(5);
        def.mics[4].name = "OH".into();
        kitdef::register(kitdef::RecordedKit {
            def,
            hits: Default::default(),
            log: Vec::new(),
        });
    }
    // r40:fix-f — and a kit nobody can read (its pack absent): only its name changes.
    let absent = KitRef::Pack {
        pack: "undo-fuzz-absent".into(),
        kit: "kit".into(),
    };
    let kits = [KitRef::default_kit(), pack, absent];
    let mut kinds = [0usize; 6];
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x51ED_270B).wrapping_add(97));
        let mut orng = Lcg(seed.wrapping_mul(0x2F6B_1A33).wrapping_add(5));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..70 {
            let mut scratch = bus.project().clone();
            let drums: Vec<TrackId> = scratch
                .tracks
                .iter()
                .filter(|t| {
                    t.instrument
                        .native()
                        .is_some_and(|n| n.kind == InstrumentKind::AcousticDrums)
                })
                .map(|t| t.id)
                .collect();
            let k = if drums.is_empty() {
                0
            } else {
                orng.below(6) as usize
            };
            let cmd = if k == 0 {
                let mut t = scratch.make_track("Drums");
                let mut spec = NativeSpec::new(InstrumentKind::AcousticDrums);
                let _ = spec.set_text(KIT_KEY, Some(kits[orng.below(3) as usize].text()));
                t.instrument = InstrumentSpec::Native(spec);
                Some(Command::InsertTrack {
                    index: 0,
                    track: Box::new(t),
                })
            } else {
                let t = drums[orng.below(drums.len() as u64) as usize];
                match k {
                    1 => change_kit(&scratch, t, &kits[orng.below(3) as usize]),
                    2 => Some(move_mic(
                        t,
                        orng.below(5) as usize,
                        [orng.below(40) as f32 - 20.0, 3.0, -4.0, 15.0, -10.0],
                    )),
                    3 => Some(set_bleed(
                        t,
                        orng.below(12) as usize,
                        orng.below(5) as usize,
                        -(orng.below(30) as f32),
                        orng.below(2) == 0,
                        orng.below(3) != 0,
                    )),
                    4 => {
                        let mut s2 = scratch.clone();
                        let p = if orng.below(2) == 0 {
                            OutputPlan::EachOwn
                        } else {
                            OutputPlan::ByFamily
                        };
                        let c = plan(&scratch, t, p, &mut |n| s2.make_strip(n)).ok();
                        scratch.next_id = scratch.next_id.max(s2.next_id);
                        c
                    }
                    _ => {
                        let mut s2 = scratch.clone();
                        plan(&scratch, t, OutputPlan::AllToMain, &mut |n| {
                            s2.make_strip(n)
                        })
                        .ok()
                    }
                }
            };
            let cmd = match cmd {
                Some(c) => c,
                None => random_command(&mut rng, &mut scratch),
            };
            bus.reserve_ids(scratch.next_id);
            if bus.execute(cmd, Origin::User).is_ok() {
                kinds[k] += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        kinds.iter().all(|k| *k > 0),
        "an edit never applied: {kinds:?}"
    );
}

// r40:tymp-ui — round 40 phase 3 (ADR 0123 amended, schema 70): a strip added to an
// instrument's family on the desk and taken out again (`SetStripAttached`), among the
// general generator's commands (a stream of its own): undo all restores the start, redo all
// the end — a strip added to a track that is later removed included.
#[test]
fn a_strip_attached_to_a_family_undoes_and_redoes_among_the_others() {
    let mut applied = 0usize;
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(70));
        let mut arng = Lcg(seed.wrapping_mul(0x5851_F42D).wrapping_add(170));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..60 {
            let mut scratch = bus.project().clone();
            let cmd = if arng.below(2) == 0 {
                let track = scratch.tracks.first().map(|t| t.id);
                let strip = scratch
                    .strips
                    .get(arng.below(scratch.strips.len().max(1) as u64) as usize)
                    .map(|s| s.id);
                match (track, strip) {
                    (Some(track), Some(id)) => Command::SetStripAttached {
                        id,
                        track: match arng.below(4) {
                            0 => None,
                            1 => Some(TrackId(9_999)),
                            _ => Some(track),
                        },
                    },
                    _ => {
                        let t = scratch.make_track("Drums");
                        Command::InsertTrack {
                            index: 0,
                            track: Box::new(t),
                        }
                    }
                }
            } else {
                random_command(&mut rng, &mut scratch)
            };
            bus.reserve_ids(scratch.next_id);
            if bus.execute(cmd, Origin::User).is_ok() {
                applied += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(applied > 0);
}

// ---- r40:drums-hyb — a Tympanum's voice (generated · hybrid, ADR 0124's third amendment),
// one step, among the other commands and the kit changes.

#[test]
fn tympanum_voice_undoes_and_redoes_among_the_others() {
    use cantus_core::inst::tympanum::cmd::change_kit;
    use cantus_core::inst::tympanum::voice::{set_voice, Voice};
    use cantus_core::inst::tympanum::{KitRef, KIT_KEY};
    let kits = [KitRef::default_kit(), KitRef::Modelled("jazz".into())];
    let mut kinds = [0usize; 3];
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x6A09_E667).wrapping_add(13));
        let mut orng = Lcg(seed.wrapping_mul(0x3C6E_F372).wrapping_add(7));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..60 {
            let mut scratch = bus.project().clone();
            let drums: Vec<TrackId> = scratch
                .tracks
                .iter()
                .filter(|t| {
                    t.instrument
                        .native()
                        .is_some_and(|n| n.kind == InstrumentKind::AcousticDrums)
                })
                .map(|t| t.id)
                .collect();
            let k = if drums.is_empty() {
                0
            } else {
                orng.below(3) as usize
            };
            let cmd = if k == 0 {
                let mut t = scratch.make_track("Drums");
                let mut spec = NativeSpec::new(InstrumentKind::AcousticDrums);
                let _ = spec.set_text(KIT_KEY, Some(kits[orng.below(2) as usize].text()));
                t.instrument = InstrumentSpec::Native(spec);
                Some(Command::InsertTrack {
                    index: 0,
                    track: Box::new(t),
                })
            } else {
                let t = drums[orng.below(drums.len() as u64) as usize];
                if k == 1 {
                    set_voice(&scratch, t, Voice::ALL[orng.below(2) as usize])
                } else {
                    change_kit(&scratch, t, &kits[orng.below(2) as usize])
                }
            };
            let cmd = match cmd {
                Some(c) => c,
                None => random_command(&mut rng, &mut scratch),
            };
            bus.reserve_ids(scratch.next_id);
            if bus.execute(cmd, Origin::User).is_ok() {
                kinds[k] += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        kinds.iter().all(|k| *k > 0),
        "an edit never applied: {kinds:?}"
    );
}

// fx3:tabula — Tabula's board (ADR 0131): its commands, `p` keys, a pedal's response and
// bank, and what a board refuses (an unknown id, a nested board, a hosted pedal, the
// seventeenth, a map to a key that is not there).
const BOARD_KINDS: usize = 13;

/// The kind and the command: 0 a board put on a strip (the guitar rig, or empty), 1 a pedal
/// in, 2 one out, 3 one moved (and onto a lane), 4 a footswitch, 5 a shape, 6 a macro's maps,
/// 7 a macro's name, 8 a pedal's parameter by its `p` key (set or cleared), 9 a pedal's
/// response, 10 a pedal's pattern, 11 a pedal that may not be one (nested, hosted, an id the
/// board holds) or the seventeenth — refused, 12 a map or key that is not there — refused.
fn fx3_board_command(rng: &mut Lcg, project: &mut Project) -> (usize, Command) {
    use cantus_core::fx::tabula::{
        guitar_rig, MacroMap, Path, Pedal, PedalId, PedalShape, MACROS, MAX_PEDALS,
    };
    let mut boards: Vec<(StripId, EffectId)> = Vec::new();
    for s in std::iter::once(StripId::MASTER).chain(project.strips.iter().map(|s| s.id)) {
        for e in project.effects_of(s).into_iter().flatten() {
            if e.spec.kind == EffectKind::Board {
                boards.push((s, e.id));
            }
        }
    }
    let kind = if boards.is_empty() || rng.below(12) == 0 {
        0
    } else {
        rng.below(BOARD_KINDS as u64) as usize
    };
    if kind == 0 {
        let strip = if rng.below(3) == 0 || project.strips.is_empty() {
            StripId::MASTER
        } else {
            project.strips[rng.below(project.strips.len() as u64) as usize].id
        };
        let mut slot = project.make_effect(EffectKind::Board);
        if rng.below(4) != 0 {
            slot.spec = guitar_rig();
        }
        let len = project.effects_of(strip).map_or(0, |c| c.len());
        return (
            0,
            Command::InsertEffect {
                strip,
                index: rng.below(len as u64 + 1) as usize,
                slot: Box::new(slot),
            },
        );
    }
    let (strip, effect) = boards[rng.below(boards.len() as u64) as usize];
    let spec = project
        .effects_of(strip)
        .unwrap()
        .iter()
        .find(|e| e.id == effect)
        .unwrap()
        .spec
        .clone();
    let pedals = spec.pedals().to_vec();
    let any_pedal = |rng: &mut Lcg| -> Option<Pedal> {
        (!pedals.is_empty()).then(|| pedals[rng.below(pedals.len() as u64) as usize].clone())
    };
    // A pedal id: mostly one the board holds, now and then one it does not.
    let some_id = |rng: &mut Lcg| match any_pedal(rng) {
        Some(p) if rng.below(6) != 0 => p.id,
        _ => PedalId(rng.below(40) as u16),
    };
    let fresh =
        cantus_core::fx::tabula::next_id(cantus_core::fx::tabula::board(&spec), std::iter::empty())
            .unwrap_or(PedalId(0));
    let allowed: Vec<EffectKind> = EffectKind::ALL
        .into_iter()
        .filter(|k| cantus_core::fx::tabula::pedal_allowed(*k))
        .collect();
    let paths = [Path::Pre, Path::A, Path::B, Path::Post];
    let a_map = |rng: &mut Lcg, p: &Pedal| {
        let infos = p.spec.kind.params();
        let info = infos[rng.below(infos.len() as u64) as usize];
        MacroMap {
            pedal: p.id,
            key: info.key.to_string(),
            from: rng.f32(info.min, info.max),
            to: rng.f32(info.min, info.max),
        }
    };
    let cmd = match kind {
        1 => {
            // fxb:lenis — one new pedal in eight is a Lapsus, so arm 10 finds one to set a
            // pattern on (with every kind equally likely, one more pedal kind left the
            // stream with no Lapsus on any board when that arm came).
            // fxb:cedo — and one in eight a Cedo, so arm 10 finds one to draw a shape on.
            let k = if rng.below(8) == 0 {
                EffectKind::TimeShaper
            } else if rng.below(7) == 0 {
                EffectKind::Ducker
            } else {
                allowed[rng.below(allowed.len() as u64) as usize]
            };
            let mut p = Pedal::new(fresh, EffectSpec::new(k));
            p.on = rng.below(4) != 0;
            p.path = paths[rng.below(4) as usize];
            if rng.below(3) == 0 {
                p.shape = Some(PedalShape::Round);
            }
            // Now and then with a map of its own (an undone removal's).
            let maps = if rng.below(3) == 0 {
                vec![(rng.below(MACROS as u64) as u8, 0, a_map(rng, &p))]
            } else {
                Vec::new()
            };
            Command::InsertPedal {
                strip,
                effect,
                index: rng.below(pedals.len() as u64 + 2) as usize,
                pedal: Box::new(p),
                maps,
            }
        }
        2 => Command::RemovePedal {
            strip,
            effect,
            pedal: some_id(rng),
        },
        3 => Command::MovePedal {
            strip,
            effect,
            pedal: some_id(rng),
            index: rng.below(pedals.len() as u64 + 1) as usize,
            path: paths[rng.below(4) as usize],
        },
        4 => Command::SetPedalOn {
            strip,
            effect,
            pedal: some_id(rng),
            on: rng.below(2) == 0,
        },
        5 => Command::SetPedalShape {
            strip,
            effect,
            pedal: some_id(rng),
            shape: [
                None,
                Some(PedalShape::Mini),
                Some(PedalShape::Wide),
                Some(PedalShape::Double),
            ][rng.below(4) as usize],
        },
        6 => {
            let m = rng.below(MACROS as u64) as u8;
            let maps = match any_pedal(rng) {
                Some(p) if rng.below(4) != 0 => {
                    let mut v = vec![a_map(rng, &p)];
                    // A second target of the same pedal: refused when it is the same key.
                    if rng.below(3) == 0 {
                        v.push(a_map(rng, &p));
                    }
                    v
                }
                _ => Vec::new(),
            };
            Command::SetMacroMaps {
                strip,
                effect,
                macro_: m,
                maps,
            }
        }
        7 => Command::SetMacroName {
            strip,
            effect,
            macro_: rng.below(MACROS as u64) as u8,
            name: match rng.below(4) {
                0 => None,
                1 => Some("  ".into()),
                n => Some(format!("Macro {n}")),
            },
        },
        8 => match any_pedal(rng) {
            Some(p) => {
                let infos = p.spec.kind.params();
                let info = infos[rng.below(infos.len() as u64) as usize];
                let key = cantus_core::fx::tabula::pedal_key(p.id, info.key);
                if rng.below(4) == 0 {
                    Command::ClearEffectParam { strip, effect, key }
                } else {
                    Command::SetEffectParam {
                        strip,
                        effect,
                        key,
                        value: rng.f32(info.min - 1.0, info.max + 1.0),
                    }
                }
            }
            None => Command::SetEffectParam {
                strip,
                effect,
                key: "ab".into(),
                value: rng.f32(-0.5, 1.5),
            },
        },
        9 => Command::SetEffectIr {
            strip,
            effect,
            ir: (rng.below(3) != 0).then(|| {
                Box::new(cantus_core::IrFile::new(format!(
                    "irs/{}.wav",
                    rng.below(9)
                )))
            }),
            pedal: Some(some_id(rng)),
        },
        // fxb:cedo — a board's Cedo pedal's shape (one time in three), sanitized and undone.
        10 if rng.below(3) == 0 => {
            use cantus_core::fx::cedo::Shape;
            use cantus_core::fx::lapsus::Point;
            Command::SetCedoShape {
                strip,
                effect,
                shape: (rng.below(4) != 0).then(|| {
                    Box::new(Shape {
                        points: (0..rng.below(5))
                            .map(|_| {
                                Point::new(rng.f32(-0.2, 1.2), rng.f32(-0.5, 1.5))
                                    .bend(rng.f32(-1.5, 1.5))
                            })
                            .collect(),
                    })
                }),
                pedal: Some(
                    match pedals.iter().find(|p| p.spec.kind == EffectKind::Ducker) {
                        Some(p) if rng.below(4) != 0 => p.id,
                        _ => some_id(rng),
                    },
                ),
            }
        }
        10 => {
            use cantus_core::fx::lapsus::{Lane, Pattern, Point};
            Command::SetLapsusPattern {
                strip,
                effect,
                lane: Lane::Time,
                slot: rng.below(40) as u8,
                pattern: (rng.below(3) != 0).then(|| {
                    Box::new(Pattern {
                        len: rng.below(7) as u8,
                        points: vec![Point::new(rng.f32(-0.2, 1.2), rng.f32(-1.5, 1.5))],
                        name: None,
                    })
                }),
                // fxb:lenis — the board's Lapsus pedal when it has one (three times in four).
                pedal: Some(
                    match pedals
                        .iter()
                        .find(|p| p.spec.kind == EffectKind::TimeShaper)
                    {
                        Some(p) if rng.below(4) != 0 => p.id,
                        _ => some_id(rng),
                    },
                ),
            }
        }
        11 => {
            let (id, k) = match rng.below(4) {
                0 => (fresh, EffectKind::Board),
                1 => (fresh, EffectKind::External),
                2 => match any_pedal(rng) {
                    Some(p) => (p.id, EffectKind::Delay),
                    None => (fresh, EffectKind::Analyzer),
                },
                _ => (fresh, EffectKind::Reverb),
            };
            // The seventeenth on a full board: refused whatever its kind.
            let k = if pedals.len() >= MAX_PEDALS {
                EffectKind::Tremolo
            } else {
                k
            };
            Command::InsertPedal {
                strip,
                effect,
                index: 0,
                pedal: Box::new(Pedal::new(id, EffectSpec::new(k))),
                maps: Vec::new(),
            }
        }
        _ => match any_pedal(rng) {
            Some(p) if rng.below(2) == 0 => Command::SetMacroMaps {
                strip,
                effect,
                macro_: 0,
                maps: vec![MacroMap {
                    pedal: p.id,
                    key: "no_such_key".into(),
                    from: 0.0,
                    to: 1.0,
                }],
            },
            _ => Command::SetEffectParam {
                strip,
                effect,
                key: format!("p{}.out", 900 + rng.below(9)),
                value: 0.0,
            },
        },
    };
    (kind, cmd)
}

// fxd:contract — the X-Y pad and the formula controller (ADRs 0144, 0145): pads and
// formulas made with routes, links, ranges, paths and inertia; a formula's text set (and
// refused when it does not compile); an input set alone (and refused past its inputs,
// out of range or on a source with none); a route into a controller's input.
const FXD_KINDS: usize = 8;

/// Formulas FL's manual publishes, and a few of Cantus's own.
const FXD_FORMULAS: [&str; 6] = [
    "0.5*Sin(SongTime*Pi)+0.5",
    "a*Sin(SongTime*Pi*b)+c",
    "Round(Frac(SongTime))",
    "b*SeededRand(Int(SongTime*a))+c",
    "If(a, saw(beat), tri(beat*2))",
    "(a+b)=1",
];
const FXD_BROKEN: [&str; 4] = ["a*Sin(", "MouseX", "1 +", "foo(1)"];

#[inline(never)]
/// A side stream's command (the main fuzz's own streams), executed: whether it applied.
/// Applied or refused, no frozen sound moves — checked here, so the command that moved one
/// is the one named (r41:fuzz-two, seed 378: a side stream's `SetStripPanLaw` moved a
/// frozen key, and the main stream's next command was blamed).
fn side_execute(bus: &mut CommandBus, cmd: Command, origin: Origin, seed: u64) -> bool {
    let shown: String = format!("{cmd:?}").chars().take(600).collect();
    let ok = bus.execute(cmd, origin).is_ok();
    cantus_core::freeze::consistent(bus.project()).unwrap_or_else(|t| {
        panic!("seed {seed}: {t:?} no longer sounds as frozen after {shown} (a side stream's)")
    });
    ok
}

/// r47:drummer — the side fuzzes' freezes (round 47's integrated review: none of them met a
/// frozen sound, so a key their commands moved went unseen): now and then a track or a strip
/// frozen, or one let go, drawn from a generator of its own and executed through
/// [`side_execute`]. Whether something is frozen after it.
fn side_freeze_step(zrng: &mut Lcg, bus: &mut CommandBus, seed: u64) -> bool {
    let mut scratch = bus.project().clone();
    if !scratch.tracks.is_empty() && zrng.below(5) == 0 {
        let cmd = if scratch.frozen_targets().is_empty() || zrng.below(3) != 0 {
            round29_freeze_pick(zrng, &mut scratch)
        } else {
            round29_freeze_command(zrng, &mut scratch)
        };
        bus.reserve_ids(scratch.next_id);
        side_execute(bus, cmd, Origin::User, seed);
    }
    !bus.project().frozen_targets().is_empty()
}

fn fxd_step(
    drng: &mut Lcg,
    bus: &mut CommandBus,
    origins: &[Origin; 5],
    controlled: &mut [[usize; 2]; FXD_KINDS],
    checkpoints: &mut Vec<Project>,
    seed: u64,
) {
    let mut scratch = bus.project().clone();
    let (k, cmd) = fxd_controller_command(drng, &mut scratch);
    bus.reserve_ids(scratch.next_id);
    let ok = side_execute(bus, cmd, origins[drng.below(5) as usize], seed);
    controlled[k][usize::from(!ok)] += 1;
    if ok {
        let mut snap = bus.project().clone();
        snap.next_id = 0;
        checkpoints.push(snap);
    }
}

fn fxd_controller_command(rng: &mut Lcg, project: &mut Project) -> (usize, Command) {
    use cantus_core::modulator::*;
    let controllers: Vec<Modulator> = project
        .all_modulators()
        .filter(|(_, m)| m.source.kind().inputs() > 0)
        .map(|(_, m)| m.clone())
        .collect();
    let mut k = rng.below(FXD_KINDS as u64) as usize;
    if controllers.is_empty() && k >= 2 {
        k = rng.below(2) as usize;
    }
    let routes = |rng: &mut Lcg, project: &Project, m: &mut Modulator| {
        for _ in 0..1 + rng.below(3) {
            let target = mod_target(rng, project);
            if m.route(&target).is_none() && target != AutoTarget::ModAmount(m.id) {
                m.routes.push(ModRoute {
                    target,
                    depth: rng.f32(-1.0, 1.0),
                });
            }
        }
    };
    let links = |rng: &mut Lcg, m: &Modulator| -> Vec<RouteLink> {
        let outputs = m.source.kind().outputs();
        let mut out = Vec::new();
        for r in &m.routes {
            if rng.below(2) == 0 {
                continue;
            }
            let output = rng.below(u64::from(outputs)) as u8;
            let range = if rng.below(2) == 0 {
                Some(RouteRange {
                    from: rng.f32(-1.0, 1.0),
                    to: rng.f32(-1.0, 1.0),
                    curve: rng.f32(-1.0, 1.0),
                })
            } else {
                None
            };
            out.push(RouteLink {
                target: r.target.clone(),
                output,
                range,
            });
        }
        out
    };
    let path = |rng: &mut Lcg| XyPath {
        points: (0..2 + rng.below(30))
            .map(|_| [rng.f32(0.0, 1.0), rng.f32(0.0, 1.0)])
            .collect(),
        beats: [0.25, 1.0, 4.0, 16.0][rng.below(4) as usize],
        smooth: rng.below(2) == 0,
    };
    let pick = |rng: &mut Lcg| controllers[rng.below(controllers.len() as u64) as usize].clone();
    let cmd = match k {
        0 | 1 => {
            let kind = if k == 0 {
                ModKind::XyPad
            } else {
                ModKind::Formula
            };
            let mut m = Modulator::new(ModulatorId(project.alloc_id()), kind);
            routes(rng, project, &mut m);
            let l = links(rng, &m);
            match &mut m.source {
                ModSource::XyPad(x) => {
                    x.x = rng.f32(0.0, 1.0);
                    x.inertia_ms = [0.0, 50.0, 800.0][rng.below(3) as usize];
                    x.path = (rng.below(2) == 0).then(|| path(rng));
                    x.play_path = rng.below(2) == 0;
                    x.links = l;
                }
                ModSource::Formula(f) => {
                    f.text = FXD_FORMULAS[rng.below(6) as usize].to_string();
                    f.bipolar = rng.below(2) == 0;
                    f.links = l;
                }
                _ => {}
            }
            let host = match rng.below(2) {
                0 if !project.tracks.is_empty() => ModHost::Track(project.tracks[0].id),
                _ => ModHost::Master,
            };
            let len = project.modulators(host).map_or(0, |l| l.len());
            Command::InsertModulator {
                host,
                index: rng.below(len as u64 + 1) as usize,
                modulator: Box::new(m),
            }
        }
        2 | 3 => {
            let mut m = controllers
                .iter()
                .find(|m| matches!(m.source, ModSource::Formula(_)))
                .cloned()
                .unwrap_or_else(|| pick(rng));
            if !matches!(m.source, ModSource::Formula(_)) {
                m.source = ModKind::Formula.source();
            }
            if let ModSource::Formula(f) = &mut m.source {
                f.text = if k == 2 {
                    FXD_FORMULAS[rng.below(6) as usize].to_string()
                } else {
                    FXD_BROKEN[rng.below(4) as usize].to_string()
                };
                f.inputs = [rng.f32(0.0, 1.0), rng.f32(0.0, 1.0), rng.f32(0.0, 1.0)];
            }
            Command::SetModulator {
                modulator: Box::new(m),
            }
        }
        4 => {
            let m = pick(rng);
            Command::SetModulatorInput {
                id: m.id,
                input: rng.below(u64::from(m.source.kind().inputs())) as u8,
                value: rng.f32(0.0, 1.0),
            }
        }
        5 => {
            let m = pick(rng);
            let other = project
                .all_modulators()
                .find(|(_, o)| o.source.kind().inputs() == 0)
                .map(|(_, o)| o.id);
            match rng.below(4) {
                0 => Command::SetModulatorInput {
                    id: m.id,
                    input: m.source.kind().inputs(),
                    value: 0.5,
                },
                1 => Command::SetModulatorInput {
                    id: m.id,
                    input: 0,
                    value: [1.5, -0.25, f32::NAN][rng.below(3) as usize],
                },
                2 => Command::SetModulatorInput {
                    id: other.unwrap_or(ModulatorId(7_777_777)),
                    input: 0,
                    value: 0.5,
                },
                _ => Command::SetModulatorInput {
                    id: ModulatorId(7_777_777),
                    input: 0,
                    value: 0.5,
                },
            }
        }
        6 => {
            let mut m = pick(rng);
            routes(rng, project, &mut m);
            let l = links(rng, &m);
            if let ModSource::XyPad(x) = &mut m.source {
                x.inertia_ms = rng.f32(0.0, 2000.0);
                x.unipolar = rng.below(2) == 0;
                x.path = Some(path(rng));
                x.play_path = rng.below(2) == 0;
            }
            if let Some(links) = m.source.links_mut() {
                *links = l;
            }
            Command::SetModulator {
                modulator: Box::new(m),
            }
        }
        _ => {
            // Another modulator drives a controller's input (one level).
            let c = pick(rng);
            let other = project
                .all_modulators()
                .map(|(_, m)| m.clone())
                .find(|m| m.id != c.id);
            let mut m = other.unwrap_or_else(|| c.clone());
            if m.id == c.id {
                // Only the controller itself: its own input is refused, so drive the master.
                m = c.clone();
                m.routes.retain(|r| r.target != AutoTarget::MasterPan);
                m.routes.push(ModRoute {
                    target: AutoTarget::MasterPan,
                    depth: 0.25,
                });
            } else {
                let target = AutoTarget::ModInput {
                    modulator: c.id,
                    input: rng.below(u64::from(c.source.kind().inputs())) as u8,
                };
                m.routes.retain(|r| r.target != target);
                if m.routes.len() < MAX_ROUTES {
                    m.routes.push(ModRoute {
                        target,
                        depth: rng.f32(-1.0, 1.0),
                    });
                }
            }
            Command::SetModulator {
                modulator: Box::new(m),
            }
        }
    };
    (k, cmd)
}

/// fxc:comparatio - a command of Comparatio's references (ADR 0143): a Comparatio inserted
/// where there is none (or now and then), else a list of references and the one compared
/// set together - grown, shrunk, re-selected, cleared, the Aequalis its match EQ went to -
/// and refused (a path twice, an empty one, one compared the list lacks, too many, a kind
/// that has none). Whether it is a `SetReferences`.
fn fxc_reference_command(rng: &mut Lcg, project: &mut Project) -> (bool, Command) {
    use cantus_core::fx::comparatio::{Reference, References};
    let mut slots: Vec<(StripId, EffectId, EffectKind)> = Vec::new();
    for s in std::iter::once(StripId::MASTER).chain(project.strips.iter().map(|s| s.id)) {
        for e in project.effects_of(s).into_iter().flatten() {
            slots.push((s, e.id, e.spec.kind));
        }
    }
    let ours: Vec<_> = slots
        .iter()
        .filter(|(_, _, k)| *k == EffectKind::Reference)
        .copied()
        .collect();
    if ours.is_empty() || rng.below(10) == 0 {
        let strip = if rng.below(2) == 0 || project.strips.is_empty() {
            StripId::MASTER
        } else {
            project.strips[rng.below(project.strips.len() as u64) as usize].id
        };
        let slot = project.make_effect(EffectKind::Reference);
        let len = project.effects_of(strip).map_or(0, |c| c.len());
        return (
            false,
            Command::InsertEffect {
                strip,
                index: len,
                slot: Box::new(slot),
            },
        );
    }
    let (strip, effect, _) = if rng.below(12) == 0 && !slots.is_empty() {
        slots[rng.below(slots.len() as u64) as usize]
    } else {
        ours[rng.below(ours.len() as u64) as usize]
    };
    let n = rng.below(5) as usize;
    let mut list: Vec<Reference> = (0..n)
        .map(|i| Reference {
            path: format!("references/song {}.wav", (i * 3 + n) % 7),
            bytes: (i as u64) * 1000,
            hash: if i % 2 == 0 {
                format!("{i:x}")
            } else {
                String::new()
            },
            // Its own playback now and then, out of range one time in nine (refused).
            playback: (i % 3 == 1).then(|| cantus_core::fx::comparatio::Playback {
                sync: if (i + n).is_multiple_of(9) {
                    5.0
                } else {
                    (i % 3) as f32
                },
                soff: i as f32 * 1.5,
                lstart: 2.0 * i as f32,
                lend: 3.0 * i as f32,
            }),
        })
        .collect();
    list.dedup_by(|a, b| a.path == b.path);
    match rng.below(10) {
        0 if !list.is_empty() => list.push(list[0].clone()),
        1 => list.push(Reference::new("")),
        2 => list.extend((0..9).map(|i| Reference::new(format!("{i}.wav")))),
        _ => {}
    }
    let selected = match rng.below(5) {
        0 => None,
        1 => Some(Box::new(cantus_core::IrFile::new(
            "references/elsewhere.wav",
        ))),
        _ => list
            .get(rng.below(list.len().max(1) as u64) as usize)
            .map(|r| Box::new(r.file())),
    };
    let eq = (rng.below(3) == 0).then(|| slots[rng.below(slots.len() as u64) as usize].1);
    // The owner, 2026-11-17: a switch as the editor makes it — the list, the one compared,
    // and its own playback brought into the unit's keys, one step.
    if rng.below(4) == 0 {
        if let Some(spec) = project
            .effects_of(strip)
            .and_then(|c| c.iter().find(|e| e.id == effect))
            .map(|e| e.spec.clone())
        {
            return (
                true,
                cantus_core::fx::comparatio::switch_command(
                    &spec,
                    strip,
                    effect,
                    References { list, eq },
                    selected.map(|b| *b),
                ),
            );
        }
    }
    let refs = (!list.is_empty() || eq.is_some() || rng.below(2) == 0)
        .then(|| Box::new(References { list, eq }));
    (
        true,
        Command::SetReferences {
            strip,
            effect,
            refs,
            selected,
        },
    )
}

/// fxc:comparatio — a Comparatio on the master and the bus that holds it (the r41 refs-ir
/// fix's tests).
fn comparatio_on_master(slot: impl FnOnce(&mut EffectSlot)) -> (CommandBus, EffectId) {
    let mut bus = CommandBus::default();
    let mut scratch = bus.project().clone();
    let mut e = scratch.make_effect(EffectKind::Reference);
    slot(&mut e);
    let id = e.id;
    bus.reserve_ids(scratch.next_id);
    bus.execute(
        Command::InsertEffect {
            strip: StripId::MASTER,
            index: 0,
            slot: Box::new(e),
        },
        Origin::User,
    )
    .expect("a Comparatio on the master");
    (bus, id)
}

/// Undo every step back to the first state the bus held after `from`, then redo them all:
/// each state exactly the one it was.
fn undo_redo_exact(bus: &mut CommandBus, states: &[Project]) {
    for i in (1..states.len()).rev() {
        assert!(bus.undo().is_some(), "undo {i} refused");
        assert_eq!(bus.project(), &states[i - 1], "after undo {i}");
    }
    for (i, s) in states.iter().enumerate().skip(1) {
        assert!(bus.redo().is_some(), "redo {i} refused");
        assert_eq!(bus.project(), s, "after redo {i}");
    }
}

fn comparatio_refs(bus: &CommandBus, id: EffectId) -> (Vec<String>, Option<String>) {
    let e = bus.project().effect(StripId::MASTER, id).expect("the slot");
    let list = e
        .spec
        .refs
        .as_deref()
        .map(|r| r.list.iter().map(|x| x.path.clone()).collect())
        .unwrap_or_default();
    (list, e.spec.ir.as_deref().map(|f| f.path.clone()))
}

/// The undo fuzz's seed 517 with Fides's key in arm 17 (r41/fuzz-two), reduced: a reference
/// set by file (`SetEffectIr`, the command ADR 0143 phase A named) on a Comparatio with no
/// list, then a list set (`SetReferences`). The list-less pair the file left was one
/// `SetReferences` refuses, so its inverse could not apply. ADR 0143's amendment: the one
/// compared is always one its list holds — `SetEffectIr` on a Comparatio lists the file in
/// the same step, its inverse the pair it replaced.
#[test]
fn a_reference_set_by_file_is_listed_and_every_step_undoes_exactly() {
    use cantus_core::fx::comparatio::{Reference, References};
    let (mut bus, id) = comparatio_on_master(|_| {});
    let mut states = vec![bus.project().clone()];
    let file = |p: &str| Some(Box::new(IrFile::new(p)));
    let ir = |bus: &mut CommandBus, p: Option<Box<IrFile>>| {
        bus.execute(
            Command::SetEffectIr {
                strip: StripId::MASTER,
                effect: id,
                ir: p,
                pedal: None,
            },
            Origin::Script,
        )
    };
    ir(&mut bus, file("references/master 3.flac")).expect("a file set");
    assert_eq!(
        comparatio_refs(&bus, id),
        (
            vec!["references/master 3.flac".to_string()],
            Some("references/master 3.flac".to_string())
        ),
        "the file compared is listed"
    );
    states.push(bus.project().clone());
    bus.execute(
        Command::SetReferences {
            strip: StripId::MASTER,
            effect: id,
            refs: Some(Box::new(References {
                list: vec![Reference::new("a.wav")],
                eq: None,
            })),
            selected: file("a.wav"),
        },
        Origin::User,
    )
    .expect("a list set");
    states.push(bus.project().clone());
    // Another file: added after what the list holds; one it holds: the list unchanged.
    ir(&mut bus, file("b.wav")).expect("a second file");
    assert_eq!(comparatio_refs(&bus, id).0, ["a.wav", "b.wav"]);
    states.push(bus.project().clone());
    ir(&mut bus, file("a.wav")).expect("a listed file");
    assert_eq!(comparatio_refs(&bus, id).0, ["a.wav", "b.wav"]);
    states.push(bus.project().clone());
    // Cleared: nothing compared, the list kept.
    ir(&mut bus, None).expect("cleared");
    assert_eq!(
        comparatio_refs(&bus, id),
        (vec!["a.wav".into(), "b.wav".into()], None)
    );
    states.push(bus.project().clone());
    // Refused: an empty path, and a ninth reference.
    assert!(ir(&mut bus, file(" ")).is_err());
    bus.execute(
        Command::SetReferences {
            strip: StripId::MASTER,
            effect: id,
            refs: Some(Box::new(References {
                list: (0..8).map(|i| Reference::new(format!("{i}.wav"))).collect(),
                eq: None,
            })),
            selected: None,
        },
        Origin::User,
    )
    .expect("eight");
    states.push(bus.project().clone());
    assert!(ir(&mut bus, file("ninth.wav")).is_err(), "a ninth");
    assert_eq!(
        bus.project(),
        states.last().unwrap(),
        "a refusal changes nothing"
    );
    ir(&mut bus, file("7.wav")).expect("one of the eight");
    states.push(bus.project().clone());
    undo_redo_exact(&mut bus, &states);
}

/// A slot that comes in whole with a pair no command would set — the file compared not in
/// its list, or a list written empty — is put back exactly by the inverse of whatever sets
/// its references next (the whole slot as it was), so undo never fails on it.
#[test]
fn a_list_less_reference_brought_in_whole_still_undoes_exactly() {
    use cantus_core::fx::comparatio::{Reference, References};
    let crafted: [fn(&mut EffectSlot); 3] = [
        |e| e.spec.ir = Some(Box::new(IrFile::new("references/master 3.flac"))),
        |e| e.spec.refs = Some(Box::default()),
        |e| {
            e.spec.ir = Some(Box::new(IrFile::new("x.wav")));
            e.spec.refs = Some(Box::new(References {
                list: vec![Reference::new("y.wav")],
                eq: None,
            }));
        },
    ];
    for craft in crafted {
        for by_file in [false, true] {
            let (mut bus, id) = comparatio_on_master(craft);
            let states = {
                let mut s = vec![bus.project().clone()];
                let cmd = if by_file {
                    Command::SetEffectIr {
                        strip: StripId::MASTER,
                        effect: id,
                        ir: Some(Box::new(IrFile::new("z.wav"))),
                        pedal: None,
                    }
                } else {
                    Command::SetReferences {
                        strip: StripId::MASTER,
                        effect: id,
                        refs: Some(Box::new(References {
                            list: vec![Reference::new("a.wav")],
                            eq: None,
                        })),
                        selected: Some(Box::new(IrFile::new("a.wav"))),
                    }
                };
                bus.execute(cmd, Origin::User).expect("applied");
                s.push(bus.project().clone());
                s
            };
            undo_redo_exact(&mut bus, &states);
        }
    }
}

// ---- r41:fides — Fides (ADR 0150): a resonator inserted, its exciter, resonators, body and
// numbers set and cleared, a modulation slot's text set, all among the other commands; undo
// all and redo all restore the song to the bit.

#[test]
fn fides_edits_undo_and_redo_among_the_others() {
    use cantus_core::inst::fides::PARAMS;
    let mut kinds = [0usize; 4];
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x510E_527F).wrapping_add(41));
        let mut orng = Lcg(seed.wrapping_mul(0x9B05_688C).wrapping_add(3));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..60 {
            let mut scratch = bus.project().clone();
            let ours: Vec<TrackId> = scratch
                .tracks
                .iter()
                .filter(|t| {
                    t.instrument
                        .native()
                        .is_some_and(|n| n.kind == InstrumentKind::Resonator)
                })
                .map(|t| t.id)
                .collect();
            let k = if ours.is_empty() {
                0
            } else {
                orng.below(4) as usize
            };
            let cmd = match k {
                0 => {
                    let mut t = scratch.make_track("Fides");
                    t.instrument =
                        InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Resonator));
                    Some(Command::InsertTrack {
                        index: 0,
                        track: Box::new(t),
                    })
                }
                1 => {
                    let track = ours[orng.below(ours.len() as u64) as usize];
                    let info = &PARAMS[orng.below(PARAMS.len() as u64) as usize];
                    let u = orng.below(1000) as f32 / 999.0;
                    Some(Command::SetInstrumentValue {
                        track,
                        key: info.key.to_string(),
                        value: info.min + (info.max - info.min) * u,
                    })
                }
                2 => {
                    let track = ours[orng.below(ours.len() as u64) as usize];
                    let info = &PARAMS[orng.below(PARAMS.len() as u64) as usize];
                    Some(Command::ClearInstrumentValue {
                        track,
                        key: info.key.to_string(),
                    })
                }
                _ => {
                    let track = ours[orng.below(ours.len() as u64) as usize];
                    let (key, text) = [
                        ("mod1.src", "mpe.press"),
                        ("mod1.dst", "bow.pressure"),
                        ("mod2.src", "macro1"),
                        ("mod2.dst", "body.size"),
                        ("macro1.name", "Body"),
                    ][orng.below(5) as usize];
                    Some(Command::SetInstrumentText {
                        track,
                        key: key.to_string(),
                        text: Some(text.to_string()),
                    })
                }
            };
            let cmd = match cmd {
                Some(c) => c,
                None => random_command(&mut rng, &mut scratch),
            };
            bus.reserve_ids(scratch.next_id);
            if bus.execute(cmd, Origin::User).is_ok() {
                kinds[k] += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        kinds.iter().all(|k| *k > 0),
        "an edit never applied: {kinds:?}"
    );
}

/// r50:notes — the notes of one track playing another (ADR 0191), among every other command
/// and instruments keyed from strips: undo all and redo all restore the song; no track ever
/// hears itself, none names a track that is gone, and the strips stay in an order with every
/// key before the tracks that wait for it. Its own fuzz, so the main one's draws do not move.
#[test]
fn notes_from_undo_and_redo_among_the_others() {
    use cantus_core::notes_from::{NoteTap, NotesFrom};
    let (mut applied, mut refused, mut taken, mut released) = (0usize, 0usize, 0usize, 0usize);
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(191));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for i in 0..90 {
            let mut scratch = bus.project().clone();
            let ids: Vec<TrackId> = scratch.tracks.iter().map(|t| t.id).collect();
            let ours = i % 3 == 0 && !ids.is_empty();
            let pick = |rng: &mut Lcg| ids[rng.below(ids.len() as u64) as usize];
            let cmd = if ours {
                let mut from = NotesFrom::of(pick(&mut rng));
                from.tap =
                    [NoteTap::Written, NoteTap::Played, NoteTap::Generated][rng.below(3) as usize];
                from.transpose = rng.below(110) as i8 - 55;
                match rng.below(9) {
                    0 => Command::RemoveTrack { id: from.track },
                    1 => Command::SetTrackNotesFrom {
                        track: pick(&mut rng),
                        from: None,
                    },
                    2 => {
                        let mut t = scratch.make_track("Layer");
                        t.notes_from = Some(from);
                        Command::InsertTrack {
                            index: rng.below(ids.len() as u64 + 1) as usize,
                            track: Box::new(t),
                        }
                    }
                    _ => Command::SetTrackNotesFrom {
                        track: pick(&mut rng),
                        from: Some(from),
                    },
                }
            } else if i % 3 == 1 {
                fides_key_command(&mut rng, &mut scratch)
            } else {
                random_command(&mut rng, &mut scratch)
            };
            bus.reserve_ids(scratch.next_id);
            let had = bus
                .project()
                .tracks
                .iter()
                .filter(|t| t.notes_from.is_some());
            let had = had.count();
            match bus.execute(cmd, Origin::User) {
                Ok(_) if ours => applied += 1,
                Err(_) if ours => refused += 1,
                _ => {}
            }
            let p = bus.project();
            let has = p.tracks.iter().filter(|t| t.notes_from.is_some()).count();
            released += usize::from(has + 1 < had);
            let order = p.strip_order();
            let at = |id: StripId| order.iter().position(|i| p.strips[*i].id == id);
            for t in p.tracks.iter().filter(|t| t.notes_from.is_some()) {
                taken += 1;
                assert!(
                    p.notes_source(t.id).is_some(),
                    "seed {seed}: a loop, or a track that is gone"
                );
                for k in p.track_waits_for(t) {
                    for d in t.destinations().into_iter().flatten() {
                        assert!(at(k) < at(d), "seed {seed}: a key after what waits for it");
                    }
                }
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        applied > 200 && refused > 50 && taken > 500 && released > 0,
        "applied {applied}, refused {refused}, taken {taken}, released {released}"
    );
}

/// r41:fides-input — an instrument's sidechain (ADR 0154): a Fides track brought in keyed
/// or not, keyed from a strip or let go, routed (into its own key: refused), swapped for
/// another instrument (its key goes with it, and comes back on undo), its key's strip
/// removed (refused while keyed) — and a key asked of an instrument that takes none.
fn fides_key_command(rng: &mut Lcg, project: &mut Project) -> Command {
    let fides: Vec<TrackId> = project
        .tracks
        .iter()
        .filter(|t| t.instrument.takes_sidechain())
        .map(|t| t.id)
        .collect();
    let strips: Vec<StripId> = project.strips.iter().map(|s| s.id).collect();
    let strip = |rng: &mut Lcg| -> Option<StripId> {
        if strips.is_empty() || rng.below(5) == 0 {
            None
        } else {
            Some(strips[rng.below(strips.len() as u64) as usize])
        }
    };
    let k = if fides.is_empty() { 0 } else { rng.below(8) };
    let pick = |rng: &mut Lcg| fides[rng.below(fides.len() as u64) as usize];
    match k {
        0 => {
            let mut t = project.make_track("Fides");
            t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Resonator));
            t.sidechain = strip(rng);
            Command::InsertTrack {
                index: rng.below(project.tracks.len() as u64 + 1) as usize,
                track: Box::new(t),
            }
        }
        1..=3 => Command::SetTrackSidechain {
            track: pick(rng),
            source: strip(rng),
        },
        4 => Command::SetTrackStrip {
            id: pick(rng),
            strip: strip(rng),
        },
        5 => Command::SetInstrument {
            track: pick(rng),
            spec: Box::new(InstrumentSpec::default()),
        },
        6 => {
            let t = pick(rng);
            match project.track(t).and_then(|t| t.sidechain) {
                Some(id) => Command::RemoveStrip { id },
                None => Command::SetTrackSidechain {
                    track: t,
                    source: strip(rng),
                },
            }
        }
        _ => {
            let other = project
                .tracks
                .iter()
                .find(|t| !t.instrument.takes_sidechain())
                .map_or_else(|| pick(rng), |t| t.id);
            Command::SetTrackSidechain {
                track: other,
                source: strip(rng),
            }
        }
    }
}

/// r41:fides-input — an instrument's sidechain among every other command (ADR 0154): undo
/// all and redo all restore the song; no stored key ever sits on an instrument that takes
/// none, or closes a loop (the strips stay in an order with every key before its track).
#[test]
fn fides_sidechain_undo_and_redo_among_the_others() {
    let (mut applied, mut refused, mut keyed) = (0usize, 0usize, 0usize);
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(79));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for i in 0..80 {
            let mut scratch = bus.project().clone();
            let cmd = if i % 2 == 0 {
                fides_key_command(&mut rng, &mut scratch)
            } else {
                random_command(&mut rng, &mut scratch)
            };
            bus.reserve_ids(scratch.next_id);
            let ours = i % 2 == 0;
            match bus.execute(cmd, Origin::User) {
                Ok(_) if ours => applied += 1,
                Err(_) if ours => refused += 1,
                _ => {}
            }
            let p = bus.project();
            for t in &p.tracks {
                assert!(
                    t.sidechain.is_none() || t.instrument.takes_sidechain(),
                    "seed {seed}: a key on an instrument that takes none"
                );
                if let Some(k) = t.sidechain {
                    keyed += 1;
                    let order = p.strip_order();
                    let at = |id: StripId| order.iter().position(|i| p.strips[*i].id == id);
                    for d in t.destinations().into_iter().flatten() {
                        assert!(
                            at(k) < at(d),
                            "seed {seed}: a key after the strip its track plays into"
                        );
                    }
                }
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        applied > 200 && refused > 20 && keyed > 100,
        "applied {applied}, refused {refused}, keyed {keyed}"
    );
}

// --- r41:take-tempo — takes through tempo changes --------------------------------------
//
// Round 41: one arm more in the main fuzz moved seed 33 onto a recorded take whose two
// windows stacked at one place — one linked, one unlinked ten frames earlier in its file —
// through a tempo rise from 63.5 to 293.4 bpm, and the take rule's check called it torn
// ("frame 94217.7 where its take puts 94228.5"). `tempo::keep` was right (ADR 0060 §4,
// review 6: a take is laid on its unlinked window's exact line; the linked one follows it by
// whole ticks); the check measured how far the linked window had sat off that line with the
// *new* map's half tick (5.1 frames) where it sat off by the old one's (23.6). The check now
// measures it in the map it was taken from (`Win::slack`), the case is pinned below, and a
// fuzz of its own mixes takes and tempo edits so no arm of the main fuzz has to draw it.

/// A 48 kHz recorded file in `p`'s pool: its id.
fn take_source(p: &mut Project) -> AudioSourceId {
    let sid = AudioSourceId(p.alloc_id());
    p.audio_pool.push(AudioSource {
        id: sid,
        name: "voice".into(),
        path: "C:/rec/voice.wav".into(),
        sample_rate: 48_000,
        channels: 1,
        frames: 384_000,
        sha256: None,
        recorded: true,
    });
    sid
}

/// Seed 33's take, minimised: a linked window and an unlinked one at the same place on one
/// line of the file (its fine offset −10 frames, under half a tick at 63.5 bpm), the linked
/// one first on the track. A rise to 293.4 bpm lays the take on the unlinked window's line
/// (the head `keep` picks among the two, being the lower line), the linked one onto it by
/// whole ticks — 10.75 frames from where it played, within half a tick of the old map. The
/// take rule holds, both windows play the take's line, and the step undoes and redoes to
/// the bit.
#[test]
fn a_linked_window_stacked_on_its_take_keeps_it_through_a_tempo_rise() {
    let mut p = Project::new("seed 33");
    p.tempo_bpm = 63.484_001_159_667_97;
    let sid = take_source(&mut p);
    let mut t = p.make_track("Voice");
    let window = |p: &mut Project, slip: i32, link: Option<LinkId>| {
        let mut c = p.make_audio_clip("voice", sid, Ticks(14_683), Ticks(10_277));
        c.offset = Ticks(1_994);
        c.audio.as_mut().unwrap().slip_frames = slip;
        c.link = link;
        c
    };
    let linked = window(&mut p, 0, Some(LinkId(96)));
    let plain = window(&mut p, -10, None);
    let (tid, lid, pid) = (t.id, linked.id, plain.id);
    t.clips.push(linked);
    t.clips.push(plain);
    p.tracks.push(t);
    let mut bus = CommandBus::new(p);
    let start = bus.project().clone();
    let before = windows_of(bus.project());
    assert_eq!(before.len(), 2);
    bus.execute(
        Command::SetTempo {
            bpm: 293.447_998_046_875,
        },
        Origin::User,
    )
    .expect("the tempo applies");
    let edited = bus.project().clone();
    let after = windows_of(&edited);
    // The take rule, as the main fuzz checks it.
    let n = takes_kept(&before, &after, &edited, true).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(n, 2);
    // Each window, against the take's exact line — the unlinked window's frame at their
    // one entry, which it keeps (half a frame); the linked one within half a tick of it
    // (the new map's: it is laid on the line by whole ticks).
    let frame = |ws: &[Win], c: ClipId| ws.iter().find(|w| w.key.1 == Some(c)).unwrap().frame;
    let line = frame(&before, pid);
    assert!((frame(&after, pid) - line).abs() <= 0.5 + 1e-9);
    let map = edited.tempo_map();
    let half = cantus_core::tempo::keep::linked_reach(
        &map,
        Ticks(14_683 - 9_216),
        Ticks(14_683),
        48_000.0,
    );
    assert!((frame(&after, lid) - line).abs() <= half + 1e-9);
    assert!(
        (frame(&before, lid) - frame(&after, lid)).abs() > half,
        "the case: the linked window moves by more than the new half tick"
    );
    let c = edited.track(tid).unwrap().clip(lid).unwrap();
    assert_eq!(
        c.offset,
        Ticks(9_216),
        "whole ticks, its fine offset its group's"
    );
    assert_eq!(c.audio.as_ref().unwrap().slip_frames, 0);
    // One step, exact both ways.
    bus.undo().unwrap();
    assert_eq!(*bus.project(), start, "undo");
    bus.redo().unwrap();
    assert_eq!(*bus.project(), edited, "redo");
    assert!(!bus.can_redo());
}

/// One draw of the takes-and-tempo fuzz: tempo edits (the song's tempo, rises and falls far
/// apart; the tempo track's commands), recorded windows laid down (forwards and reversed,
/// linked or not), a window of one take stacked on another — an unlinked twin a few frames
/// off, a linked one a tick off (seed 33's shape), a sibling of its group further on its
/// line — splits, links made and let go, slips, re-anchors and removals.
fn take_tempo_command(rng: &mut Lcg, project: &mut Project, sid: AudioSourceId) -> Command {
    let tracks: Vec<TrackId> = project.tracks.iter().map(|t| t.id).collect();
    let track = tracks[rng.below(tracks.len() as u64) as usize];
    let audio: Vec<Clip> = project
        .track(track)
        .map(|t| {
            t.clips
                .iter()
                .filter(|c| c.audio.is_some())
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let picked = audio
        .get(rng.below(audio.len().max(1) as u64) as usize)
        .cloned();
    let k = rng.below(13);
    let Some(c) = picked.filter(|_| k >= 7) else {
        return match k {
            0..=2 | 7.. => Command::SetTempo {
                bpm: f64::from(rng.f32(20.0, 300.0)),
            },
            3 | 4 => round29_tempo_command(rng, project),
            _ => {
                let start = rng.below(60_000) as i64;
                let length = 1 + rng.below(12_000) as i64;
                let mut c = project.make_audio_clip("take", sid, Ticks(start), Ticks(length));
                c.offset = Ticks(rng.below(12_500) as i64 - 500);
                let a = c.audio.as_mut().unwrap();
                a.slip_frames = rng.below(81) as i32 - 40;
                a.reverse = rng.below(6) == 0;
                if rng.below(3) == 0 {
                    c.link = Some(LinkId(project.alloc_id()));
                }
                Command::InsertClip {
                    track,
                    clip: Box::new(c),
                }
            }
        };
    };
    match k {
        7 | 8 => {
            // Another window of the take: stacked on it, or further on its line.
            let mut w = c.clone();
            w.id = ClipId(project.alloc_id());
            match rng.below(3) {
                0 => {
                    w.link = None;
                    let a = w.audio.as_mut().unwrap();
                    a.slip_frames += rng.below(41) as i32 - 20;
                }
                1 => {
                    w.link = Some(LinkId(project.alloc_id()));
                    w.offset += Ticks(rng.below(3) as i64 - 1);
                }
                _ => {
                    // Its group's sibling (the same content), later on the same line.
                    let d = rng.below(6_000) as i64;
                    w.start += Ticks(d);
                    w.offset += Ticks(d);
                }
            }
            Command::InsertClip {
                track,
                clip: Box::new(w),
            }
        }
        9 if c.length.0 > 1 => {
            // A split by tick arithmetic: the halves share the origin and fine offset.
            let cut = 1 + rng.below(c.length.0 as u64 - 1) as i64;
            let mut right = c.clone();
            right.id = ClipId(project.alloc_id());
            right.start = c.start + Ticks(cut);
            right.length = c.length - Ticks(cut);
            right.offset = c.offset + Ticks(cut);
            Command::Batch {
                label_key: "cmd.split_clip".into(),
                commands: vec![
                    Command::SetClipBounds {
                        track,
                        clip: c.id,
                        start: c.start,
                        length: Ticks(cut),
                    },
                    Command::InsertClip {
                        track,
                        clip: Box::new(right),
                    },
                ],
            }
        }
        10 => Command::SetClipLink {
            track,
            clip: c.id,
            link: (rng.below(2) == 0).then(|| LinkId(project.alloc_id())),
        },
        11 => {
            if rng.below(2) == 0 {
                Command::SetClipOffset {
                    track,
                    clip: c.id,
                    offset: c.offset + Ticks(rng.below(201) as i64 - 100),
                }
            } else {
                // A fine offset moved: refused on a linked window (it is its group's).
                let slip = c.audio.as_ref().unwrap().slip_frames;
                Command::SetClipAnchors {
                    track,
                    anchors: vec![(c.id, c.offset, slip + rng.below(61) as i32 - 30)],
                }
            }
        }
        _ => Command::RemoveClip { track, clip: c.id },
    }
}

/// Takes and tempo edits mixed in a fuzz of their own (round 41, after seed 33), so the
/// main fuzz's draws — which move whenever it gains an arm — are not what covers them: after
/// every tempo edit applied (alone, or as a gesture of merged frames) each take keeps its
/// frame where it comes in and its windows on its line (`takes_kept`, the main fuzz's rule),
/// links still share their content, and every step undoes and redoes to the bit. Seed 33's
/// shape — a linked window and an unlinked one of one take on one line — is counted, so the
/// draws cannot drift off it unseen. `CANTUS_FUZZ_SEEDS` runs more.
#[test]
fn takes_through_tempo_edits_keep_their_lines_and_undo_exactly() {
    let plain_tempo = |c: &Command| {
        matches!(
            c,
            Command::SetTempo { .. }
                | Command::SetTempoTrack { .. }
                | Command::InsertTempoPoint { .. }
                | Command::RemoveTempoPoint { .. }
                | Command::SetTempoPoint { .. }
        )
    };
    // Tempo edits applied, gestures among them, windows checked, stacked lines (a linked
    // and an unlinked window of one take) through a tempo edit, take edits applied, refused.
    let (mut tempos, mut gestures, mut checked, mut stacked) = (0usize, 0usize, 0usize, 0usize);
    let (mut edits, mut refused) = (0usize, 0usize);
    for seed in fuzz_seeds(1..=200) {
        let mut rng = Lcg(seed.wrapping_mul(0x9E37_79B9).wrapping_add(4_141));
        let mut p = Project::new("takes");
        p.tempo_bpm = f64::from(rng.f32(40.0, 240.0));
        let sid = take_source(&mut p);
        for name in ["Voice", "Guitar"] {
            let t = p.make_track(name);
            p.tracks.push(t);
        }
        let mut bus = CommandBus::new(p);
        let norm = |p: &Project| {
            let mut p = p.clone();
            p.next_id = 0;
            p
        };
        let mut checkpoints = vec![norm(bus.project())];
        for step in 0..80u64 {
            let mut scratch = bus.project().clone();
            let cmd = take_tempo_command(&mut rng, &mut scratch, sid);
            bus.reserve_ids(scratch.next_id);
            let shown: String = format!("{cmd:?}").chars().take(400).collect();
            let tempo = cantus_core::tempo::keep::changes_tempo(&cmd);
            let before = tempo.then(|| windows_of(bus.project()));
            let gesture = matches!(
                cmd,
                Command::SetTempo { .. }
                    | Command::SetTempoTrack { .. }
                    | Command::SetTempoPoint { .. }
            ) && rng.below(4) == 0;
            let plain = plain_tempo(&cmd);
            let result = if gesture {
                let key = MergeKey::of(&("takes", seed, step));
                let first = bus.execute_merging(cmd.clone(), Origin::User, key);
                if first.is_ok() {
                    let mut last = cmd.clone();
                    for _ in 0..1 + rng.below(5) {
                        let frame = jittered(&last, &mut rng);
                        if bus
                            .execute_merging(frame.clone(), Origin::User, key)
                            .is_ok()
                        {
                            last = frame;
                        }
                    }
                    bus.end_gesture();
                    gestures += 1;
                }
                first
            } else {
                bus.execute(cmd, Origin::User)
            };
            links::check(bus.project())
                .unwrap_or_else(|e| panic!("seed {seed}: {e} after {shown}"));
            let Ok(()) = result else {
                refused += 1;
                continue;
            };
            if let Some(b) = before.as_ref() {
                tempos += 1;
                checked += takes_kept(b, &windows_of(bus.project()), bus.project(), plain)
                    .unwrap_or_else(|e| panic!("seed {seed}, step {step}: {e} after {shown}"));
                stacked += usize::from(b.iter().any(|x| {
                    x.linked
                        && b.iter().any(|y| {
                            !y.linked
                                && (y.source, y.reverse, y.start) == (x.source, x.reverse, x.start)
                                && (y.line - x.line).abs() <= 1.0 + x.slack
                                && (y.line - x.line).abs() > 1.0
                        })
                }));
            } else {
                edits += 1;
            }
            checkpoints.push(norm(bus.project()));
        }
        for i in (1..checkpoints.len()).rev() {
            assert!(bus.undo().is_some(), "seed {seed}: undo {i}");
            assert_eq!(
                norm(bus.project()),
                checkpoints[i - 1],
                "seed {seed}: undo to checkpoint {}",
                i - 1
            );
        }
        assert!(!bus.can_undo(), "seed {seed}");
        for (i, want) in checkpoints.iter().enumerate().skip(1) {
            assert!(bus.redo().is_some(), "seed {seed}: redo {i}");
            assert_eq!(norm(bus.project()), *want, "seed {seed}: redo {i}");
        }
        assert!(!bus.can_redo(), "seed {seed}");
    }
    eprintln!(
        "takes and tempo: {tempos} tempo edits ({gestures} gestures), {checked} windows \
         checked, {stacked} with a linked window off its take's line, {edits} take edits, \
         {refused} refused"
    );
    // The floors for the default 200 seeds (scaled down for fewer by hand).
    let seeds = fuzz_seeds(1..=200).count();
    assert!(
        tempos >= seeds * 15 && checked >= seeds * 40 && stacked >= seeds / 4,
        "too few: {tempos} tempo edits, {checked} windows, {stacked} stacked lines"
    );
    assert!(gestures > 0 && edits >= seeds * 20 && refused > 0);
}

// --- r42:contract — the project's and the tracks' tuning, the notes' articulation ----------

/// r42:contract — a tuning or an articulation (ADRs 0155, 0158): the project's tuning set
/// (a diapason, a temperament in a key, a Scala scale, the MTS-ESP master's, back to the
/// default, and out of range: refused), a track's (follow, equal, its own, an unknown track:
/// refused), and some notes' articulation and bow (a note named twice: refused).
///
/// r42 fix2-model (review 8): also a keyboard map — linear or a pattern, `x` entries, the
/// cases `check` refuses (first key past last, a key past 127, a reference frequency that is
/// zero, negative or not finite, more entries than its size); a temperament key past B and
/// a diapason that is not finite (refused).
fn tuning_command(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::note_art::{Articulation, Bow, BowPart, BowStart, NoteArt};
    use cantus_core::play_profile::{NoteTech, Tech, TechId, TECHS}; // r45:roll
    use cantus_core::tuning::{
        KeyboardMap, ScalaScale, ScaleDegree, Temperament, TrackTuning, Tuning, TuningSystem,
    };
    let key_of = |rng: &mut Lcg| -> u8 {
        if rng.below(12) == 0 {
            128 + rng.below(128) as u8 // past 127: refused as a first or last key
        } else {
            rng.below(128) as u8
        }
    };
    let map = |rng: &mut Lcg| -> KeyboardMap {
        let size = rng.below(14) as u32;
        let (mut first, mut last) = (key_of(rng), key_of(rng));
        if rng.below(4) != 0 && first > last {
            std::mem::swap(&mut first, &mut last); // mostly in order; else refused
        }
        let entries = size + u32::from(rng.below(10) == 0); // one too many: refused
        KeyboardMap {
            size,
            first_key: first,
            last_key: last,
            middle_key: rng.below(128) as u8,
            reference_key: rng.below(128) as u8,
            reference_hz: match rng.below(10) {
                0 => f64::NAN,
                1 => 0.0,
                2 => -440.0,
                3 => f64::INFINITY,
                4 => 440.0,
                _ => f64::from(rng.f32(20.0, 2_000.0)),
            },
            octave_degree: rng.below(13) as u32,
            mapping: (0..entries)
                .map(|_| (rng.below(4) != 0).then(|| rng.below(u64::from(size.max(1)) + 2) as u32))
                .collect(),
        }
    };
    let tuning = |rng: &mut Lcg| -> Tuning {
        let system = match rng.below(5) {
            0 => TuningSystem::Equal,
            1 | 2 => TuningSystem::Temperament {
                id: Temperament::ALL[rng.below(Temperament::ALL.len() as u64) as usize],
                key: if rng.below(10) == 0 {
                    12 + rng.below(244) as u8 // past B: refused
                } else {
                    rng.below(12) as u8
                },
                follow_song_key: rng.below(2) == 0,
            },
            3 => TuningSystem::Scale(ScalaScale {
                description: "fuzz".into(),
                degrees: (1..=1 + rng.below(30))
                    .map(|i| {
                        if i % 3 == 0 {
                            ScaleDegree::Ratio(i + 1, i)
                        } else {
                            ScaleDegree::Cents(i as f64 * 37.5)
                        }
                    })
                    .collect(),
            }),
            _ => TuningSystem::External,
        };
        let a4_hz = match rng.below(7) {
            0 | 1 => 440.0,
            2 => 415.0,
            3 | 4 => f64::from(rng.f32(380.0, 480.0)),
            5 => 600.0, // out of range: refused
            _ => [f64::NAN, f64::INFINITY, f64::NEG_INFINITY][rng.below(3) as usize], // refused
        };
        let scale = matches!(system, TuningSystem::Scale(_));
        Tuning {
            a4_hz,
            system,
            map: (rng.below(if scale { 2 } else { 6 }) == 0).then(|| map(rng)),
        }
    };
    let tracks: Vec<TrackId> = project.tracks.iter().map(|t| t.id).collect();
    match rng.below(6) {
        0 | 1 => Command::SetProjectTuning {
            tuning: Box::new(if rng.below(4) == 0 {
                Tuning::default()
            } else {
                tuning(rng)
            }),
        },
        2 | 3 if !tracks.is_empty() => Command::SetTrackTuning {
            track: tracks[rng.below(tracks.len() as u64) as usize],
            tuning: match rng.below(3) {
                0 => TrackTuning::Follow,
                1 => TrackTuning::Equal,
                _ => TrackTuning::Own {
                    tuning: tuning(rng),
                },
            },
        },
        2 | 3 => Command::SetTrackTuning {
            track: TrackId(u64::MAX),
            tuning: TrackTuning::Equal,
        },
        _ => {
            let found = project.tracks.iter().find_map(|t| {
                t.clips
                    .iter()
                    .find(|c| !c.notes.is_empty())
                    .map(|c| (t.id, c.id, c.notes.iter().map(|n| n.id).collect::<Vec<_>>()))
            });
            let Some((track, clip, ids)) = found else {
                return random_command(rng, project);
            };
            let art = |rng: &mut Lcg| {
                (rng.below(4) != 0).then(|| NoteArt {
                    articulation: Articulation::ALL
                        [rng.below(Articulation::ALL.len() as u64) as usize],
                    bow: match rng.below(3) {
                        0 => None,
                        1 => Some(Bow::Down),
                        _ => Some(Bow::Up),
                    },
                    // r42 arcus-expr (ADR 0162): the bow's start, its part, the string.
                    start: match rng.below(3) {
                        0 => None,
                        1 => Some(BowStart::String),
                        _ => Some(BowStart::Air),
                    },
                    part: (rng.below(2) == 0)
                        .then(|| BowPart::ALL[rng.below(BowPart::ALL.len() as u64) as usize]),
                    string: (rng.below(3) == 0).then(|| 1 + rng.below(4) as u8),
                })
            };
            // The draws on `rng` are the arm's before round 45, so every other arm of the fuzz
            // sees the same stream it saw.
            let mut arts = Vec::new();
            for id in &ids {
                if rng.below(2) == 0 {
                    arts.push((*id, art(rng)));
                }
            }
            if rng.below(8) == 0 {
                if let Some(first) = arts.first().copied() {
                    arts.push(first); // a note named twice: refused
                }
            }
            // r45:roll (ADR 0170): from a second generator, seeded by the song — techniques of
            // every group, their values, a track's own, the direction and the string, or none;
            // or a hosted map.
            let mut r2 = Lcg(project
                .next_id
                .wrapping_mul(0x9E37_79B9)
                .wrapping_add(ids.len() as u64 * 7 + 45));
            if r2.below(4) == 0 {
                return tech_map_command(&mut r2, project);
            }
            let techs = |r: &mut Lcg, a: Option<NoteArt>| -> Option<NoteTech> {
                match r.below(3) {
                    0 => a.map(NoteTech::from_art),
                    1 => None,
                    _ => {
                        let mut n = NoteTech::EMPTY;
                        for _ in 0..r.below(5) {
                            let id = if r.below(6) == 0 {
                                // r45:fix-engine (A-M5) — an own technique of any group.
                                let g = cantus_core::play_profile::Group::ALL[r.below(8) as usize];
                                TechId::own(g, r.below(4) as u16)
                            } else {
                                TECHS[r.below(TECHS.len() as u64) as usize].id
                            };
                            let (lo, hi) = id.def().map_or((0, 0), |d| d.param.range());
                            let value = if hi > lo {
                                lo + r.below((hi - lo) as u64 + 1) as i16
                            } else {
                                0
                            };
                            // r45:fix-engine (A-L2) — now and then out of range: refused whole.
                            let value = if r.below(40) == 0 { hi + 1 } else { value };
                            n = n.with(Tech::with(id, value));
                        }
                        n.dir = [None, Some(Bow::Down), Some(Bow::Up)][r.below(3) as usize];
                        n.string = (r.below(3) == 0).then(|| 1 + r.below(6) as u8);
                        Some(n)
                    }
                }
            };
            let techs: Vec<_> = arts
                .into_iter()
                .map(|(id, a)| (id, techs(&mut r2, a)))
                .collect();
            Command::SetNoteTech { track, clip, techs }
        }
    }
}

/// r45:roll — a hosted map (ADR 0170), sometimes one that cannot be stored (refused whole),
/// sometimes none (removed), sometimes on a track that is not there.
fn tech_map_command(rng: &mut Lcg, project: &Project) -> Command {
    use cantus_core::play_profile::{TechId, TECHS};
    use cantus_core::play_profile_map::{OwnTech, TechMap, TechMapEntry, TechOut};
    let tracks: Vec<TrackId> = project.tracks.iter().map(|t| t.id).collect();
    let track = if tracks.is_empty() || rng.below(10) == 0 {
        TrackId(u64::MAX)
    } else {
        tracks[rng.below(tracks.len() as u64) as usize]
    };
    let out = |rng: &mut Lcg| match rng.below(3) {
        0 => TechOut::Key {
            key: rng.below(130) as u8,
            velocity: rng.below(128) as u8,
        },
        1 => TechOut::Cc {
            cc: rng.below(125) as u8,
            value: rng.below(128) as u8,
        },
        _ => TechOut::Program {
            program: rng.below(129) as u8,
        },
    };
    let map = (rng.below(4) != 0).then(|| {
        let own: Vec<OwnTech> = (0..rng.below(3))
            .map(|n| {
                // r45:fix-engine (A-M5) — the group rides in the number (now and then a
                // number that disagrees: refused whole).
                let group = rng.below(8) as u16;
                let said = if rng.below(10) == 0 {
                    (group + 1) % 8
                } else {
                    group
                };
                OwnTech {
                    n: (said << 11) | n as u16,
                    name: format!("own {n}"),
                    group: group as u8,
                }
            })
            .collect();
        let entries = (0..rng.below(5))
            .map(|_| TechMapEntry {
                tech: if rng.below(5) == 0 && !own.is_empty() {
                    TechId::user(own[rng.below(own.len() as u64) as usize].n)
                } else if rng.below(5) == 0 {
                    TechId::user(rng.below(3) as u16)
                } else {
                    TECHS[rng.below(TECHS.len() as u64) as usize].id
                },
                out: (0..rng.below(4)).map(|_| out(rng)).collect(),
            })
            .collect();
        Box::new(TechMap {
            entries,
            default: (0..rng.below(3)).map(|_| out(rng)).collect(),
            own,
            hidden_keys: (rng.below(2) == 0).then(|| {
                let lo = rng.below(128) as u8;
                (lo, lo.saturating_add(rng.below(16) as u8))
            }),
        })
    });
    Command::SetTechMap { track, map }
}

/// r42:contract — tunings and articulations among every other command: undo all and redo all
/// restore the song; a stored tuning always passes its own command's check.
#[test]
fn tuning_and_articulation_undo_and_redo_among_the_others() {
    let (mut applied, mut refused, mut merged) = (0usize, 0usize, 0usize);
    let (mut maps, mut unmapped) = (0usize, 0usize);
    for seed in fuzz_seeds(1..=40) {
        let mut rng = Lcg(seed.wrapping_mul(0x9E37_79B9).wrapping_add(80));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for i in 0..80 {
            let mut scratch = bus.project().clone();
            let ours = i % 2 == 0;
            let cmd = if ours {
                tuning_command(&mut rng, &mut scratch)
            } else {
                random_command(&mut rng, &mut scratch)
            };
            bus.reserve_ids(scratch.next_id);
            // r42 fix2-model (review 8): the window's path — a tuning moved frame by frame,
            // merged into one undo step under its control's key (`views::tuning::
            // set_merging`) — as often as the plain one.
            let merge = match &cmd {
                Command::SetProjectTuning { .. } => Some(u64::MAX),
                Command::SetTrackTuning { track, .. } => Some(track.0),
                _ => None,
            }
            .filter(|_| ours && rng.below(2) == 0);
            let result = match merge {
                Some(salt) => {
                    let key = MergeKey::of(&("tuning", "a4", salt));
                    let before = bus.project().clone();
                    let r = bus.execute_merging(cmd.clone(), Origin::User, key);
                    if r.is_ok() {
                        // More frames of the same gesture, each a nudged diapason.
                        let mut frame = cmd.clone();
                        for _ in 0..rng.below(4) {
                            nudge_a4(&mut frame, rng.f32(-3.0, 3.0));
                            let _ = bus.execute_merging(frame.clone(), Origin::User, key);
                        }
                        bus.end_gesture();
                        merged += 1;
                        // The gesture is one step: undone, it gives the song before it back.
                        let after = bus.project().clone();
                        assert!(bus.undo().is_some(), "seed {seed}: the gesture's undo");
                        let mut back = bus.project().clone();
                        back.next_id = before.next_id;
                        assert_eq!(back, before, "seed {seed}: one undo step");
                        assert!(bus.redo().is_some(), "seed {seed}: the gesture's redo");
                        let mut again = bus.project().clone();
                        again.next_id = after.next_id;
                        assert_eq!(again, after, "seed {seed}: redone whole");
                    }
                    r
                }
                None => bus.execute(cmd, Origin::User),
            };
            match result {
                Ok(_) if ours => applied += 1,
                Err(_) if ours => refused += 1,
                _ => {}
            }
            let p = bus.project();
            assert!(
                cantus_core::tuning_cmd::check(&p.tuning).is_ok(),
                "seed {seed}: a stored project tuning its command refuses"
            );
            for t in &p.tracks {
                assert!(
                    cantus_core::tuning_cmd::check_track(&t.tuning).is_ok(),
                    "seed {seed}: a stored track tuning its command refuses"
                );
            }
            if let Some(m) = &p.tuning.map {
                maps += 1;
                unmapped += usize::from(m.mapping.iter().any(Option::is_none));
            }
            // Every stored tuning resolves: each key a pitch in range, or unmapped.
            for k in p.tuning.offsets().0.iter().enumerate() {
                let (key, o) = (k.0 as f64, f64::from(*k.1));
                assert!(
                    o.is_nan() || (-36.0..=135.0001).contains(&(key + o)),
                    "seed {seed}: key {key} at {o}"
                );
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        applied > 400 && refused > 40,
        "applied {applied}, refused {refused}"
    );
    assert!(
        merged > 40 && maps > 20 && unmapped > 5,
        "merged {merged}, maps {maps}, with x entries {unmapped}"
    );
}

/// r42 fix2-model (review 8): a merged frame of a tuning gesture — its diapason nudged.
fn nudge_a4(cmd: &mut Command, by: f32) {
    use cantus_core::tuning::TrackTuning;
    let t = match cmd {
        Command::SetProjectTuning { tuning } => Some(&mut **tuning),
        Command::SetTrackTuning {
            tuning: TrackTuning::Own { tuning },
            ..
        } => Some(tuning),
        _ => None,
    };
    if let Some(t) = t {
        t.a4_hz += f64::from(by);
    }
}

// r42:chorda-presets — round 42 (ADR 0098's eighth amendment): Chorda's voicing by hand, from a
// stream of its own among the general generator's commands, so the main test's projects stay
// the ones they were.
/// Chorda's voicing controls set (and a character preset applied whole) among the others: undo
/// all restores the start, redo all the end; each kind applied, the refusal refused.
#[test]
fn chordas_voicing_by_hand_undoes_and_redoes_among_the_others() {
    let origins = [
        Origin::User,
        Origin::Script,
        Origin::Ai,
        Origin::Mcp,
        Origin::System,
    ];
    let mut voiced = [[0usize; 2]; VOICING_KINDS];
    for seed in 1..=60u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x3C6E_F372).wrapping_add(88));
        let mut vrng = Lcg(seed.wrapping_mul(0x7A3B_19C5).wrapping_add(142));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..80 {
            let mut scratch = bus.project().clone();
            let (k, cmd) = if vrng.below(2) == 0 {
                let (k, c) = round42_voicing_command(&mut vrng, &mut scratch);
                (Some(k), c)
            } else {
                (None, random_command(&mut rng, &mut scratch))
            };
            bus.reserve_ids(scratch.next_id);
            let ok = bus.execute(cmd, origins[vrng.below(5) as usize]).is_ok();
            if let Some(k) = k {
                voiced[k][usize::from(!ok)] += 1;
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        voiced[..VOICING_KINDS - 1].iter().all(|k| k[0] > 0) && voiced[VOICING_KINDS - 1][1] > 0,
        "round 42's voicing commands never applied or never refused: {voiced:?}"
    );
}

/// Kinds of [`round42_voicing_command`]: 0 a track made a Chorda, 1 a voicing control set
/// (anywhere in its range, past it clamped), 2 a character's controls set at once (a batch,
/// one undo step), 3 a control set on an instrument that has none (refused).
const VOICING_KINDS: usize = 4;

/// A Chorda's voicing on a random track: made a Chorda, one control set, several set as a
/// character preset sets them; or a voicing key on another instrument (refused).
fn round42_voicing_command(rng: &mut Lcg, project: &mut Project) -> (usize, Command) {
    use cantus_core::inst::chorda::PARAMS;
    let keys: Vec<&str> = PARAMS
        .iter()
        .map(|i| i.key)
        .filter(|k| k.starts_with("voicing."))
        .collect();
    let chordas: Vec<TrackId> = project
        .tracks
        .iter()
        .filter(|t| {
            t.instrument
                .native()
                .is_some_and(|n| n.kind == InstrumentKind::Chorda)
        })
        .map(|t| t.id)
        .collect();
    if chordas.is_empty() || rng.below(10) == 0 {
        let Some(track) = project.tracks.first().map(|t| t.id) else {
            let mut t = project.make_track("Piano");
            t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Chorda));
            return (
                0,
                Command::InsertTrack {
                    index: 0,
                    track: Box::new(t),
                },
            );
        };
        return (
            0,
            Command::SetInstrument {
                track,
                spec: Box::new(InstrumentSpec::Native(NativeSpec::new(
                    InstrumentKind::Chorda,
                ))),
            },
        );
    }
    let track = chordas[rng.below(chordas.len() as u64) as usize];
    let set = |rng: &mut Lcg| {
        let key = keys[rng.below(keys.len() as u64) as usize];
        let i = cantus_core::inst::chorda::param(key).unwrap();
        // A little past either end now and then: the spec clamps it.
        let span = i.max - i.min;
        Command::SetInstrumentValue {
            track,
            key: key.to_string(),
            value: rng.f32(i.min - 0.1 * span, i.max + 0.1 * span),
        }
    };
    match rng.below(6) {
        0..=2 => (1, set(rng)),
        3 | 4 => {
            let n = 2 + rng.below(6) as usize;
            let commands = (0..n).map(|_| set(rng)).collect();
            (
                2,
                Command::Batch {
                    label_key: "cmd.fx_preset".into(),
                    commands,
                },
            )
        }
        _ => {
            let other = project.tracks.iter().find(|t| {
                t.instrument
                    .native()
                    .is_some_and(|n| n.kind != InstrumentKind::Chorda)
            });
            match other {
                Some(t) => (
                    3,
                    Command::SetInstrumentValue {
                        track: t.id,
                        key: "voicing.knock".into(),
                        value: 2.0,
                    },
                ),
                // No other native instrument: a key Chorda does not hold (refused too).
                None => (
                    3,
                    Command::SetInstrumentValue {
                        track,
                        key: "voicing.no_such".into(),
                        value: 1.0,
                    },
                ),
            }
        }
    }
}

// r46:drum-song — round 46 (ADR 0179): a drum part laid from the song's sections (its clips
// taken away and put in, the part set, one batch), a block changed and laid again, a part
// taken away, from a stream of their own among the general generator's commands.
/// Drum parts laid among the others: undo all restores the start, redo all the end; the
/// linked clips stay equal; each kind applied, the part that is not valid refused.
#[test]
fn drum_parts_laid_from_sections_undo_and_redo_among_the_others() {
    let origins = [
        Origin::User,
        Origin::Script,
        Origin::Ai,
        Origin::Mcp,
        Origin::System,
    ];
    let mut done = [[0usize; 2]; DRUM_PART_KINDS];
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x3C6E_F372).wrapping_add(88));
        let mut drng = Lcg(seed.wrapping_mul(0x2F1B_7A55).wrapping_add(146));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..80 {
            let mut scratch = bus.project().clone();
            let (k, cmd) = if drng.below(2) == 0 {
                let (k, c) = round46_drum_part_command(&mut drng, &mut scratch);
                (Some(k), c)
            } else {
                (None, random_command(&mut rng, &mut scratch))
            };
            bus.reserve_ids(scratch.next_id);
            let ok = bus.execute(cmd, origins[drng.below(5) as usize]).is_ok();
            if let Some(k) = k {
                done[k][usize::from(!ok)] += 1;
            }
            assert!(
                cantus_core::links::check(bus.project()).is_ok(),
                "seed {seed}: linked clips drifted"
            );
            // r46:drum-song (review 9): a part never outlives its track.
            assert!(
                bus.project()
                    .drum_parts
                    .iter()
                    .all(|p| bus.project().track(p.track).is_some()),
                "seed {seed}: a drum part outlived its track"
            );
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        done[..DRUM_PART_KINDS - 1].iter().all(|k| k[0] > 0) && done[DRUM_PART_KINDS - 1][1] > 0,
        "round 46's drum-part commands never applied or never refused: {done:?}"
    );
}

/// Kinds of [`round46_drum_part_command`]: 0 a section added after the last, 1 a part laid
/// (a new one, or a block changed — Vary, fills, crash — and laid again), 2 a part taken
/// away, 3 a part that is not valid (refused).
const DRUM_PART_KINDS: usize = 4;

fn round46_drum_part_command(rng: &mut Lcg, project: &mut Project) -> (usize, Command) {
    use cantus_core::arrange::{ArrangeCommand, Section, SectionId};
    use cantus_core::drumgroove::FillLength;
    use cantus_core::drumgroove_lib::GrooveLib;
    use cantus_core::drumsong as ds;
    let tracks: Vec<TrackId> = project.tracks.iter().map(|t| t.id).collect();
    let k = rng.below(10);
    if tracks.is_empty() || project.sections.len() < 2 || k < 2 {
        let at = project
            .sections
            .iter()
            .map(|s| s.end())
            .max()
            .unwrap_or(Ticks::ZERO);
        let bar = project.time_signature.ticks_per_bar();
        let names = ["Intro", "Verse", "Chorus", "Verse", "Bridge", "Chorus"];
        let section = Section {
            id: SectionId(project.alloc_id()),
            start: at,
            length: Ticks(bar.0 * (2 + 2 * rng.below(4) as i64)),
            name: names[rng.below(names.len() as u64) as usize].into(),
            color: None,
        };
        return (
            0,
            Command::Arrange(ArrangeCommand::InsertSection {
                index: project.sections.len(),
                section,
            }),
        );
    }
    let track = tracks[rng.below(tracks.len() as u64) as usize];
    let lib = GrooveLib::builtin();
    let mut part = ds::part_of(project, track)
        .cloned()
        .unwrap_or_else(|| ds::from_sections(project, track, lib, ds::DEFAULT_STYLE));
    match k {
        2..=6 if !part.blocks.is_empty() => {
            let i = rng.below(part.blocks.len() as u64) as usize;
            let meter = project.time_signature;
            let b = &mut part.blocks[i];
            b.vary = rng.below(7) as i8 - 3;
            b.seed = rng.below(1000) as u32;
            b.fill.every = [0u8, 4, 8][rng.below(3) as usize];
            b.fill.length = FillLength::ALL[rng.below(3) as usize];
            b.fill.crash = rng.below(2) == 0;
            b.fills = if b.fill.every > 0 {
                ds::fills_for(lib, &b.groove.meta.style.clone(), meter, b.fill.length)
            } else {
                Vec::new()
            };
            let only = (rng.below(2) == 0).then(|| b.name.clone());
            let (cmd, next, _) =
                ds::lay_command(project, &part, only.as_deref(), &[], &ds::Naming::plain());
            project.next_id = project.next_id.max(next);
            match cmd {
                Some(cmd) => (1, cmd),
                None => (2, Command::SetDrumPart { track, part: None }),
            }
        }
        7 => (2, Command::SetDrumPart { track, part: None }),
        8 if !part.blocks.is_empty() => {
            part.blocks[0].vary = 9;
            (
                3,
                Command::SetDrumPart {
                    track,
                    part: Some(Box::new(part)),
                },
            )
        }
        // r46:drum-song (review): a part taken away with its unedited clips.
        9 => match ds::remove_command(project, track) {
            Some(cmd) => (2, cmd),
            None => (2, Command::SetDrumPart { track, part: None }),
        },
        _ => {
            let (cmd, next, _) = ds::lay_command(project, &part, None, &[], &ds::Naming::plain());
            project.next_id = project.next_id.max(next);
            match cmd {
                Some(cmd) => (1, cmd),
                None => (2, Command::SetDrumPart { track, part: None }),
            }
        }
    }
}

// --- r46:input-well — a strip's own time offset (ADR 0176 §4, schema 97) ----------------
//
// Its own fuzz, as round 41's sidechain: an arm drawn in the main fuzz would move every
// later draw of its seeds.

/// A strip's offset: in range, past it (clamped), not finite (refused), on a strip that is
/// not there (refused).
fn strip_delay_command(rng: &mut Lcg, project: &Project) -> Command {
    let id = match project
        .strips
        .get(rng.below(project.strips.len() as u64 + 1) as usize)
    {
        Some(s) => s.id,
        None => StripId(9_999_999),
    };
    let delay_ms = match rng.below(6) {
        0 => f32::NAN,
        1 => rng.f32(-400.0, 400.0),
        2 => 0.0,
        _ => rng.f32(-100.0, 100.0),
    };
    Command::SetStripDelay { id, delay_ms }
}

#[test]
fn strip_delay_undo_and_redo_among_the_others() {
    let (mut applied, mut refused, mut frozen) = (0usize, 0usize, 0usize);
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x9E37_79B9).wrapping_add(461));
        let mut zrng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(4_611)); // r47:drummer
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for i in 0..80 {
            frozen += usize::from(side_freeze_step(&mut zrng, &mut bus, seed)); // r47:drummer
            let mut scratch = bus.project().clone();
            let ours = i % 2 == 0;
            let cmd = if ours {
                strip_delay_command(&mut rng, &scratch)
            } else {
                random_command(&mut rng, &mut scratch)
            };
            bus.reserve_ids(scratch.next_id);
            // r47:drummer — applied or refused, no frozen sound moves (`side_execute`).
            match side_execute(&mut bus, cmd, Origin::User, seed) {
                true if ours => applied += 1,
                false if ours => refused += 1,
                _ => {}
            }
            let max = cantus_core::STRIP_DELAY_MAX_MS;
            assert!(
                bus.project()
                    .strips
                    .iter()
                    .all(|s| s.delay_ms.is_finite() && s.delay_ms.abs() <= max),
                "seed {seed}: an offset out of range"
            );
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        applied > 300 && refused > 60 && frozen > 200,
        "applied {applied}, refused {refused}, steps with a frozen sound {frozen}"
    );
}

// --- r46:clip-make — made clips (ADR 0180, schema 100) -------------------------------------

/// r46:clip-make — set, change or clear an audio clip's make; now and then one that is
/// refused (out of range, on a note clip, on a warped or pitch-edited clip).
fn make_command(rng: &mut Lcg, project: &mut Project) -> Command {
    use cantus_core::make::{
        Make, MakeKind, MakeVoice, RiserSettings, StutterSettings, SwellSettings, TapeStopSettings,
    };
    // Audio clips that can be made (a warped, pitch-edited or bound one refuses: its own
    // tests hold that); none yet: a rename.
    let clips: Vec<(TrackId, Clip)> = project
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter().map(move |c| (t.id, c.clone())))
        .filter(|(_, c)| {
            c.audio
                .as_ref()
                .is_some_and(|a| a.warp.is_none() && a.pitch.is_none() && a.ara.is_none())
        })
        .collect();
    if clips.is_empty() {
        return Command::SetProjectName {
            name: format!("M{}", rng.below(100)),
        };
    }
    let (track, clip) = clips[rng.below(clips.len() as u64) as usize].clone();
    let mut r = RiserSettings {
        semitones: rng.below(49) as f32 - 24.0,
        tension: rng.below(21) as f32 / 10.0 - 1.0,
        voice: if rng.below(2) == 0 {
            MakeVoice::Tape
        } else {
            MakeVoice::Voice
        },
        reverb: rng.below(11) as f32 / 10.0,
        silence_beats: rng.below(3) as f64 * 0.5,
        ..RiserSettings::default()
    };
    if rng.below(20) == 0 {
        r.width = 3.0; // out of range: refused
    }
    // Cleared only where there is one to clear (a no-op is no step).
    let has = clip.audio.as_ref().is_some_and(|a| a.make.is_some());
    let make = (!has || rng.below(4) != 0).then(|| {
        let first = rng.below(48_000) as i64;
        Box::new(Make {
            // Every kind (round 46's six), now and then one out of range.
            kind: match rng.below(6) {
                0 => MakeKind::Downlifter(r),
                1 => MakeKind::Swell(SwellSettings {
                    beats: 0.25 + rng.below(16) as f64 * 0.25,
                    with_note: rng.below(2) == 0,
                    ..SwellSettings::default()
                }),
                2 => MakeKind::Reverse,
                3 => MakeKind::TapeStop(TapeStopSettings {
                    beats: rng.below(9) as f64 * 0.5,
                    depth: -1.0 - rng.below(60) as f32,
                    ..TapeStopSettings::default()
                }),
                4 => MakeKind::Stutter(StutterSettings {
                    steps: rng.below(8) as u8, // 0 and 7: refused
                    ..StutterSettings::default()
                }),
                _ => MakeKind::Riser(r),
            },
            from: (first, first + 1 + rng.below(96_000) as i64),
            seconds: 0.5 + rng.below(16) as f64 * 0.5,
            beat_s: 0.5,
        })
    });
    Command::SetClipMake {
        track,
        clip: clip.id,
        make,
        // Never merged here: every applied command is a step the walk back undoes.
        merge: 0,
    }
}

// --- r47:inserts — chains past ten (ADR 0181) -----------------------------------------------
//
// Its own fuzz, as round 46's offset: one strip (or the master) is grown well past FL's ten
// while the general generator's commands run among it, and every insert command meets the
// long chain at places past the tenth.

/// An insert command on `host`'s chain: in at any place (most often), moved, bypassed,
/// mixed, taken out.
fn long_chain_command(rng: &mut Lcg, project: &Project, host: StripId) -> Option<Command> {
    let chain = project.effects_of(host)?;
    let len = chain.len();
    let pick = |rng: &mut Lcg| chain[rng.below(len as u64) as usize].id;
    Some(match rng.below(8) {
        _ if len == 0 => return None,
        0 => Command::MoveEffect {
            strip: host,
            effect: pick(rng),
            index: rng.below(len as u64) as usize,
        },
        1 => Command::SetEffectBypass {
            strip: host,
            effect: pick(rng),
            bypass: rng.below(2) == 0,
        },
        2 => Command::SetEffectMix {
            strip: host,
            effect: pick(rng),
            mix: rng.f32(0.0, 1.0),
        },
        3 if len > 12 => Command::RemoveEffect {
            strip: host,
            effect: pick(rng),
        },
        _ => return None,
    })
}

#[test]
fn chains_past_ten_undo_and_redo_among_the_others() {
    let mut longest = 0usize;
    let (mut past_ten, mut others) = (0usize, 0usize);
    for seed in 1..=30u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x51ED_27A3).wrapping_add(471));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for i in 0..120 {
            let mut scratch = bus.project().clone();
            let host = if seed % 3 == 0 {
                StripId::MASTER
            } else {
                scratch.strips[(seed as usize) % scratch.strips.len()].id
            };
            let cmd = if i % 3 == 2 {
                random_command(&mut rng, &mut scratch)
            } else {
                let ours = long_chain_command(&mut rng, &scratch, host);
                match ours {
                    Some(c) => c,
                    None => {
                        let len = scratch.effects_of(host).map_or(0, Vec::len);
                        let slot = scratch.make_effect(fuzz_kind(&mut rng, &scratch));
                        Command::InsertEffect {
                            strip: host,
                            index: rng.below(len as u64 + 1) as usize,
                            slot: Box::new(slot),
                        }
                    }
                }
            };
            let deep = match &cmd {
                Command::InsertEffect { index, .. } | Command::MoveEffect { index, .. } => {
                    *index >= 10
                }
                _ => false,
            };
            bus.reserve_ids(scratch.next_id);
            match bus.execute(cmd, Origin::User) {
                Ok(_) if deep => past_ten += 1,
                Ok(_) => others += 1,
                Err(_) => {}
            }
            if let Some(c) = bus.project().effects_of(host) {
                longest = longest.max(c.len());
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        longest >= 30 && past_ten > 300 && others > 300,
        "longest {longest}, past ten {past_ten}, others {others}"
    );
}

// r47:drummer — round 47 (ADR 0183): a kit track's feel (each row's swing and humanise, the
// hi-hat's map) set, changed and taken away, from a stream of its own among the general
// generator's commands (an arm drawn in the main fuzz would move every later draw).
/// Kinds of [`round47_drum_feel_command`]: 0 a row's feel set, 1 the hat's map set, 2 the
/// feel taken away, 3 a feel that is not valid (refused).
const DRUM_FEEL_KINDS: usize = 4;

fn round47_drum_feel_command(rng: &mut Lcg, project: &Project) -> (usize, Command) {
    use cantus_core::drumfeel::{feel_of, DrumFeel, HatCc, RowFeel, SwingGrid};
    let tracks: Vec<TrackId> = project.tracks.iter().map(|t| t.id).collect();
    let track = match tracks.get(rng.below(tracks.len() as u64 + 1) as usize) {
        Some(t) => *t,
        None => TrackId(9_999_999),
    };
    let feel = feel_of(project, track)
        .cloned()
        .unwrap_or_else(|| DrumFeel::new(track));
    match rng.below(8) {
        0..=3 => {
            let mut row = RowFeel::new([36u8, 38, 42, 46][rng.below(4) as usize]);
            row.swing = 50 + rng.below(26) as u8;
            row.grid = if rng.below(2) == 0 {
                SwingGrid::Eighths
            } else {
                SwingGrid::Sixteenths
            };
            row.timing_ms = rng.below(41) as u8;
            row.level_pct = rng.below(51) as u8;
            row.seed = rng.below(100) as u32;
            // r48:kits (ADR 0189) — the row's M and S; or its keys, as the grid sets them.
            (row.mute, row.solo) = (rng.below(4) == 0, rng.below(6) == 0);
            let key = [row.key];
            let on = rng.below(2) == 0;
            let pressed = match rng.below(6) {
                0 => cantus_core::drumfeel::mute_row(project, track, &key, on),
                1 => cantus_core::drumfeel::solo_row(project, track, &key, on),
                2 => cantus_core::drumfeel::toggle_heard(project, track, &key),
                _ => None,
            };
            if let Some(c) = pressed {
                return (0, c);
            }
            let feel = feel.with_row(row);
            (
                0,
                Command::SetDrumFeel {
                    track,
                    feel: Some(Box::new(feel)),
                },
            )
        }
        4 => {
            let mut feel = feel;
            feel.hat = Some(HatCc {
                cc: [4u8, 2, 16][rng.below(3) as usize],
                closed: 127,
                open: rng.below(91) as u8,
            });
            (
                1,
                Command::SetDrumFeel {
                    track,
                    feel: Some(Box::new(feel)),
                },
            )
        }
        5 => (2, Command::SetDrumFeel { track, feel: None }),
        _ => {
            // Past the swing's reach, or another track's feel.
            let mut bad = feel;
            if rng.below(2) == 0 {
                let mut row = RowFeel::new(38);
                row.swing = 76 + rng.below(20) as u8;
                bad.rows = vec![row];
            } else {
                bad.track = TrackId(track.0 ^ 1);
                bad.rows = vec![RowFeel {
                    timing_ms: 5,
                    ..RowFeel::new(42)
                }];
            }
            (
                3,
                Command::SetDrumFeel {
                    track,
                    feel: Some(Box::new(bad)),
                },
            )
        }
    }
}

/// Drum feels among the others: undo all restores the start, redo all the end; a feel never
/// outlives its track; each kind applied, the feel that is not valid refused.
#[test]
fn drum_feels_set_and_taken_away_undo_and_redo_among_the_others() {
    let origins = [
        Origin::User,
        Origin::Script,
        Origin::Ai,
        Origin::Mcp,
        Origin::System,
    ];
    let mut done = [[0usize; 2]; DRUM_FEEL_KINDS];
    let mut frozen = 0usize;
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x5D2B_9A31).wrapping_add(47));
        let mut frng = Lcg(seed.wrapping_mul(0x1F83_D9AB).wrapping_add(183));
        let mut zrng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(183));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..80 {
            frozen += usize::from(side_freeze_step(&mut zrng, &mut bus, seed));
            let mut scratch = bus.project().clone();
            let (k, cmd) = if frng.below(2) == 0 {
                let (k, c) = round47_drum_feel_command(&mut frng, &scratch);
                (Some(k), c)
            } else {
                (None, random_command(&mut rng, &mut scratch))
            };
            bus.reserve_ids(scratch.next_id);
            let ok = side_execute(&mut bus, cmd, origins[frng.below(5) as usize], seed);
            if let Some(k) = k {
                done[k][usize::from(!ok)] += 1;
            }
            let p = bus.project();
            assert!(
                p.drum_feel.iter().all(|f| p.track(f.track).is_some()),
                "seed {seed}: a drum feel outlived its track"
            );
            assert!(
                p.drum_feel.windows(2).all(|w| w[0].track < w[1].track),
                "seed {seed}: the feels are kept sorted"
            );
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let stuck = bus.undo_label_key().map(str::to_owned);
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all (stuck at {stuck:?})");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        done[..DRUM_FEEL_KINDS - 1].iter().all(|k| k[0] > 0)
            && done[DRUM_FEEL_KINDS - 1][0] == 0
            && done[DRUM_FEEL_KINDS - 1][1] > 0,
        "round 47's drum-feel commands never applied or never refused: {done:?}"
    );
    assert!(frozen > 200, "steps with a frozen sound: {frozen}");
}

// --- r47:inserts — a strip straight to a device output (ADR 0181 §7, schema 101) ----------
//
// Its own fuzz, as the offset's: an arm drawn in the main fuzz would move every later draw
// of its seeds.

/// A strip's device output: a pair, a mono channel, none again, past the bound (refused),
/// on a strip that is not there (refused) — and a strip's output among them, so the two
/// routes cross.
fn strip_device_out_command(rng: &mut Lcg, project: &Project) -> Command {
    let pick = |rng: &mut Lcg| match project
        .strips
        .get(rng.below(project.strips.len() as u64 + 1) as usize)
    {
        Some(s) => s.id,
        None => StripId(9_999_999),
    };
    let id = pick(rng);
    if rng.below(5) == 0 {
        let to = pick(rng);
        return Command::SetStripOutput {
            id,
            output: (to.0 != 9_999_999).then_some(to),
        };
    }
    let out = match rng.below(6) {
        0 => None,
        1 => Some(DeviceOut::stereo(rng.below(8) as u16 * 2)),
        2 => Some(DeviceOut::mono(rng.below(16) as u16)),
        3 => Some(DeviceOut::stereo(MAX_DEVICE_OUT + 1)),
        _ => Some(DeviceOut::stereo(2)),
    };
    Command::SetStripDeviceOut { id, out }
}

#[test]
fn strip_device_out_undo_and_redo_among_the_others() {
    let (mut applied, mut refused, mut frozen) = (0usize, 0usize, 0usize);
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x9E37_79B9).wrapping_add(4_701));
        let mut zrng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(4_701)); // r47:drummer
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for i in 0..80 {
            frozen += usize::from(side_freeze_step(&mut zrng, &mut bus, seed)); // r47:drummer
            let mut scratch = bus.project().clone();
            let ours = i % 2 == 0;
            let cmd = if ours {
                strip_device_out_command(&mut rng, &scratch)
            } else {
                random_command(&mut rng, &mut scratch)
            };
            bus.reserve_ids(scratch.next_id);
            // r47:drummer — applied or refused, no frozen sound moves (`side_execute`).
            match side_execute(&mut bus, cmd, Origin::User, seed) {
                true if ours => applied += 1,
                false if ours => refused += 1,
                _ => {}
            }
            let p = bus.project();
            assert!(
                p.strips.iter().all(|s| s
                    .device_out
                    .is_none_or(|o| o.first <= MAX_DEVICE_OUT && !p.is_vca(s.id))),
                "seed {seed}: a device output out of bounds or on a VCA"
            );
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        applied > 300 && refused > 40 && frozen > 200,
        "applied {applied}, refused {refused}, steps with a frozen sound {frozen}"
    );
}

// --- r47:recorder — the recorder's takes (ADR 0182, schema 102) ----------------------------
//
// Its own fuzz (an arm drawn in the main fuzz would move every later draw of its seeds).

/// r47:recorder — a recorder put on a strip or the master now and then; otherwise its takes
/// set: one kept (a source put in the pool first, in the same step's batch), one deleted,
/// trimmed, normalised or renamed; now and then one refused (a trim outside its file, a
/// source not in the pool, an id past the next, a gain not finite, another kind's slot).
fn recorder_takes_command(rng: &mut Lcg, project: &mut Project) -> (bool, Command) {
    use cantus_core::fx::strip_rec::{RecTake, Takes};
    let mut slots: Vec<(StripId, EffectId, EffectKind, Option<Takes>)> = Vec::new();
    for s in std::iter::once(StripId::MASTER).chain(project.strips.iter().map(|s| s.id)) {
        for e in project.effects_of(s).into_iter().flatten() {
            slots.push((s, e.id, e.spec.kind, e.spec.takes.as_deref().cloned()));
        }
    }
    let ours: Vec<_> = slots
        .iter()
        .filter(|(_, _, k, _)| *k == EffectKind::Recorder)
        .cloned()
        .collect();
    if ours.is_empty() || rng.below(12) == 0 {
        let strip = if rng.below(3) == 0 || project.strips.is_empty() {
            StripId::MASTER
        } else {
            project.strips[rng.below(project.strips.len() as u64) as usize].id
        };
        let slot = project.make_effect(EffectKind::Recorder);
        let len = project.effects_of(strip).map_or(0, |c| c.len());
        return (
            false,
            Command::InsertEffect {
                strip,
                index: rng.below(len as u64 + 1) as usize,
                slot: Box::new(slot),
            },
        );
    }
    let (strip, effect, _, takes) = if rng.below(15) == 0 && !slots.is_empty() {
        slots[rng.below(slots.len() as u64) as usize].clone()
    } else {
        ours[rng.below(ours.len() as u64) as usize].clone()
    };
    let mut t = takes.unwrap_or_default();
    let mut pre = Vec::new();
    match rng.below(7) {
        // Keep one: its file put in the pool in the same step.
        0 | 1 => {
            let sid = AudioSourceId(project.alloc_id());
            let frames = 1_000 + rng.below(100_000);
            pre.push(Command::InsertAudioSource {
                source: AudioSource {
                    id: sid,
                    name: format!("take {}", t.next),
                    path: format!("C:/rec/take {sid}.wav"),
                    sample_rate: 48_000,
                    channels: 2,
                    frames,
                    sha256: None,
                    recorded: true,
                },
            });
            let at = (rng.below(3) != 0).then(|| rng.below(100_000) as f64 + 0.25);
            t.list.push(RecTake::new(
                t.next,
                sid,
                format!("Toma {}", t.next + 1),
                at,
                frames,
            ));
            t.next += 1;
        }
        2 if !t.list.is_empty() => {
            let i = rng.below(t.list.len() as u64) as usize;
            t.list.remove(i);
        }
        3 if !t.list.is_empty() => {
            let i = rng.below(t.list.len() as u64) as usize;
            let x = &mut t.list[i];
            let first = rng.below(x.frames);
            x.first = first;
            x.end = first + 1 + rng.below(x.frames - first);
            if rng.below(12) == 0 {
                x.end = x.frames + 5; // refused
            }
        }
        4 if !t.list.is_empty() => {
            let i = rng.below(t.list.len() as u64) as usize;
            t.list[i].gain_db = match rng.below(12) {
                0 => f32::NAN, // refused
                1 => 60.0,     // refused
                _ => rng.f32(-24.0, 24.0),
            };
        }
        5 if !t.list.is_empty() => {
            let i = rng.below(t.list.len() as u64) as usize;
            t.list[i].name = format!("N{}", rng.below(50));
        }
        _ => {
            // Refused: a take whose file is not in the pool, or an id past the next.
            let id = if rng.below(2) == 0 {
                t.next + 3
            } else {
                t.next
            };
            t.list.push(RecTake::new(
                id,
                AudioSourceId(9_999_999),
                "x".into(),
                None,
                10,
            ));
            t.next += 1;
        }
    }
    let set = Command::SetRecTakes {
        strip,
        effect,
        takes: Some(Box::new(t)),
    };
    if pre.is_empty() {
        return (true, set);
    }
    pre.push(set);
    (
        true,
        Command::Batch {
            label_key: "cmd.strip_rec_takes".into(),
            commands: pre,
        },
    )
}

#[test]
fn recorder_takes_undo_and_redo_among_the_others() {
    let (mut applied, mut refused, mut frozen) = (0usize, 0usize, 0usize);
    for seed in fuzz_seeds(1..=40) {
        let mut rng = Lcg(seed.wrapping_mul(0x9E37_79B9).wrapping_add(4747));
        let mut zrng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(4747)); // r47:drummer
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for i in 0..80 {
            frozen += usize::from(side_freeze_step(&mut zrng, &mut bus, seed)); // r47:drummer
            let mut scratch = bus.project().clone();
            let (ours, cmd) = if i % 2 == 0 {
                recorder_takes_command(&mut rng, &mut scratch)
            } else {
                (false, random_command(&mut rng, &mut scratch))
            };
            bus.reserve_ids(scratch.next_id);
            // r47:drummer — applied or refused, no frozen sound moves (`side_execute`).
            match side_execute(&mut bus, cmd, Origin::User, seed) {
                true if ours => applied += 1,
                false if ours => refused += 1,
                _ => {}
            }
            // Every recorder's takes are a list a command may set, their files in the pool.
            let p = bus.project();
            for s in std::iter::once(StripId::MASTER).chain(p.strips.iter().map(|s| s.id)) {
                for e in p.effects_of(s).into_iter().flatten() {
                    if let Some(t) = e.spec.takes.as_deref() {
                        assert_eq!(e.spec.kind, EffectKind::Recorder, "seed {seed}");
                        assert!(t.valid().is_ok(), "seed {seed}: {:?}", t.valid());
                        // r47 integration — the recorder's ask: every take's file in the pool.
                        assert!(
                            t.list.iter().all(|k| p.audio_source(k.source).is_some()),
                            "seed {seed}: a take whose file is not in the pool"
                        );
                    }
                }
            }
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        applied > 300 && refused > 40 && frozen > 200,
        "applied {applied}, refused {refused}, steps with a frozen sound {frozen}"
    );
}

// --- r48:motor — a note's step: its chance, repeats, pan and fine pitch (ADR 0188, schema 104)
/// Kinds of [`round48_step_command`]: 0 a selection's property set, 1 one put back to its
/// default, 2 a whole step, 3 refused (out of range, a note twice, a note not there).
const STEP_KINDS: usize = 4;

fn round48_step_command(rng: &mut Lcg, project: &Project) -> Option<(usize, Command)> {
    use cantus_core::note_step::{command_for, NoteStep, StepProp};
    let clips: Vec<(TrackId, ClipId)> = project
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter().map(move |c| (t, c)))
        .filter(|(_, c)| !c.notes.is_empty())
        .map(|(t, c)| (t.id, c.id))
        .collect();
    if clips.is_empty() {
        return None;
    }
    let (track, clip) = clips[rng.below(clips.len() as u64) as usize];
    let ids: Vec<NoteId> = project
        .track(track)?
        .clip(clip)?
        .notes
        .iter()
        .map(|n| n.id)
        .filter(|_| rng.below(2) == 0)
        .collect();
    let prop = StepProp::ALL[rng.below(4) as usize];
    let (lo, hi) = prop.range();
    let value = lo + rng.below((hi - lo) as u64 + 1) as i32;
    let of = |v: i32| -> Vec<(NoteId, i32)> { ids.iter().map(|id| (*id, v)).collect() };
    match rng.below(8) {
        0..=3 => Some((0, command_for(project, track, clip, prop, &of(value))?)),
        4 => Some((
            1,
            command_for(project, track, clip, prop, &of(prop.rest()))?,
        )),
        5 if !ids.is_empty() => {
            let s = NoteStep {
                chance: rng.below(101) as u8,
                repeat: 1 + rng.below(8) as u8,
                pan: (rng.below(201) as i32 - 100) as i8,
                fine: 0,
            }
            .clamped();
            Some((
                2,
                Command::SetNoteSteps {
                    track,
                    clip,
                    prop,
                    steps: ids.iter().map(|id| (*id, Some(s))).collect(),
                },
            ))
        }
        _ => {
            let id = *ids.first()?;
            let bad = NoteStep {
                repeat: 0,
                ..NoteStep::PLAIN
            };
            let steps = match rng.below(3) {
                0 => vec![(id, Some(bad))],
                1 => vec![(id, None), (id, None)],
                _ => vec![(id, None), (NoteId(u64::MAX - 7), None)],
            };
            Some((
                3,
                Command::SetNoteSteps {
                    track,
                    clip,
                    prop,
                    steps,
                },
            ))
        }
    }
}

/// Steps set among the other commands: undo all restores the start, redo all the end; a
/// step that says nothing is never kept; each kind applied, the bad ones refused.
#[test]
fn note_steps_undo_and_redo_among_the_others() {
    let mut done = [[0usize; 2]; STEP_KINDS];
    let mut frozen = 0usize;
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed.wrapping_mul(0x5D2B_9A31).wrapping_add(48));
        let mut srng = Lcg(seed.wrapping_mul(0x1F83_D9AB).wrapping_add(188));
        let mut zrng = Lcg(seed.wrapping_mul(0x2545_F491).wrapping_add(188));
        let mut bus = CommandBus::default();
        let start = bus.project().clone();
        for _ in 0..100 {
            frozen += usize::from(side_freeze_step(&mut zrng, &mut bus, seed));
            let mut scratch = bus.project().clone();
            let step = if srng.below(2) == 0 {
                round48_step_command(&mut srng, &scratch)
            } else {
                None
            };
            let (k, cmd) = match step {
                Some((k, c)) => (Some(k), c),
                None => (None, random_command(&mut rng, &mut scratch)),
            };
            bus.reserve_ids(scratch.next_id);
            let ok = side_execute(&mut bus, cmd, Origin::User, seed);
            if let Some(k) = k {
                done[k][usize::from(!ok)] += 1;
            }
            let steps = || {
                let p = bus.project();
                let notes = p.tracks.iter().flat_map(|t| &t.clips);
                notes.flat_map(|c| &c.notes).filter_map(|n| n.step)
            };
            assert!(
                steps().all(|s| s.is_valid() && s.stored().is_some()),
                "seed {seed}: a step that is not valid, or says nothing"
            );
        }
        let mut end = bus.project().clone();
        while bus.undo().is_some() {}
        let stuck = bus.undo_label_key().map(str::to_owned);
        let mut back = bus.project().clone();
        back.next_id = start.next_id;
        assert_eq!(back, start, "seed {seed}: undo all (stuck at {stuck:?})");
        while bus.redo().is_some() {}
        let mut again = bus.project().clone();
        again.next_id = 0;
        end.next_id = 0;
        assert_eq!(again, end, "seed {seed}: redo all");
    }
    assert!(
        done[..STEP_KINDS - 1].iter().all(|k| k[0] > 0)
            && done[STEP_KINDS - 1][0] == 0
            && done[STEP_KINDS - 1][1] > 0,
        "round 48's step commands never applied or never refused: {done:?}"
    );
    assert!(frozen > 200, "steps with a frozen sound: {frozen}");
}
