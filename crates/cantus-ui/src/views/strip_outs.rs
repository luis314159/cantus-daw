//! r47:inserts — where a strip's output goes (ADR 0181 §7; FL's insert output selector): the
//! master, another strip, or straight to one of the interface's outputs. The insert panel's
//! foot and the inspector list the same rows: *Master*, the strips it may go to, then the
//! interface's outputs grouped as the input menu groups its inputs — the pairs under
//! *‹interface› · stereo*, each channel under *‹interface› · mono* — named the user's way
//! first, then the driver's, else *Out n*. An output another strip plays into is dimmed with
//! that strip's name (two may share it: they sum). A strip routed to outputs the interface
//! does not have plays on the master, and its value says so.

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use cantus_core::{Command, DeviceOut, Project, StripId};

/// Where a strip's output goes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Master,
    Strip(StripId),
    Device(DeviceOut),
}

/// One row of the list.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Band(String),
    Pick {
        target: Target,
        label: String,
        /// The other strip that already plays into this output.
        taken: Option<String>,
        current: bool,
    },
}

/// Where `strip` goes now.
pub fn current(p: &Project, strip: StripId) -> Target {
    match p.strip(strip) {
        Some(s) => match (s.device_out, s.output) {
            (Some(d), _) => Target::Device(d),
            (None, Some(o)) => Target::Strip(o),
            (None, None) => Target::Master,
        },
        None => Target::Master,
    }
}

/// The interface's name for its outputs' bands: the pictures' demo interface, else the
/// open device's; a handle without a stream (it names itself `none`) says *Interface*.
pub fn device_name(app: &CantusApp) -> String {
    let named = match &app.audio_setup.demo {
        Some(d) => d.device.trim().to_string(),
        None => app.engine.device_name.trim().to_string(),
    };
    if named.is_empty() || named == "none" {
        t("inserts.out.device")
    } else {
        named
    }
}

/// `out`'s label: its name (the user's, else the driver's), else *Out 3*, *Out 3-4*.
pub fn output_label(out: DeviceOut) -> String {
    let mut b = String::new();
    if crate::audio_setup::names::write_output(usize::from(out.first), out.stereo, &mut b) {
        return b;
    }
    let n = out.first + 1;
    if out.stereo {
        tf(
            "inserts.out.pair",
            &[("a", &n.to_string()), ("b", &(n + 1).to_string())],
        )
    } else {
        tf("inserts.out.mono", &[("n", &n.to_string())])
    }
}

fn overlaps(a: DeviceOut, b: DeviceOut) -> bool {
    let (a0, a1) = (a.first, a.first + a.width());
    let (b0, b1) = (b.first, b.first + b.width());
    a0 < b1 && b0 < a1
}

/// The list for `strip` on an interface of `channels` outputs.
pub fn rows(app: &CantusApp, strip: StripId, channels: usize) -> Vec<Row> {
    let p = app.project();
    let now = current(p, strip);
    let mut v = vec![Row::Pick {
        target: Target::Master,
        label: t("mixer.look.master"),
        taken: None,
        current: now == Target::Master,
    }];
    for x in p.strips.iter().filter(|x| {
        x.id != strip && x.on_desk() && !p.is_vca(x.id) && !p.routing_would_cycle(strip, Some(x.id))
    }) {
        v.push(Row::Pick {
            target: Target::Strip(x.id),
            label: crate::views::route_menu::strip_label(app, x.id),
            taken: None,
            current: now == Target::Strip(x.id),
        });
    }
    if p.is_vca(strip) || channels == 0 {
        return v;
    }
    let device = device_name(app);
    let taken = |d: DeviceOut| {
        p.strips
            .iter()
            .filter(|x| x.id != strip)
            .find(|x| x.device_out.is_some_and(|o| overlaps(o, d)))
            .map(|x| crate::views::route_menu::strip_label(app, x.id))
    };
    let pick = |v: &mut Vec<Row>, d: DeviceOut| {
        v.push(Row::Pick {
            target: Target::Device(d),
            label: output_label(d),
            taken: taken(d),
            current: now == Target::Device(d),
        })
    };
    if channels >= 2 {
        v.push(Row::Band(tf(
            "input_well.band.stereo",
            &[("device", &device)],
        )));
        for i in 0..(channels / 2) as u16 {
            pick(&mut v, DeviceOut::stereo(i * 2));
        }
    }
    v.push(Row::Band(tf(
        "input_well.band.mono",
        &[("device", &device)],
    )));
    for c in 0..channels.min(usize::from(cantus_core::MAX_DEVICE_OUT) + 1) as u16 {
        pick(&mut v, DeviceOut::mono(c));
    }
    v
}

/// The command that sends `strip` to `to` — one undo step, the other route cleared — or
/// `None` when it already goes there.
pub fn command(p: &Project, strip: StripId, to: Target) -> Option<Command> {
    let s = p.strip(strip)?;
    let mut v = Vec::new();
    match to {
        Target::Master | Target::Strip(_) => {
            let output = match to {
                Target::Strip(x) => Some(x),
                _ => None,
            };
            if s.device_out.is_some() {
                v.push(Command::SetStripDeviceOut {
                    id: strip,
                    out: None,
                });
            }
            if s.output != output {
                v.push(Command::SetStripOutput { id: strip, output });
            }
        }
        Target::Device(d) => {
            if s.output.is_some() {
                v.push(Command::SetStripOutput {
                    id: strip,
                    output: None,
                });
            }
            if s.device_out != Some(d) {
                v.push(Command::SetStripDeviceOut {
                    id: strip,
                    out: Some(d),
                });
            }
        }
    }
    match v.len() {
        0 => None,
        1 => v.pop(),
        _ => Some(Command::Batch {
            label_key: "cmd.set_strip_output".into(),
            commands: v,
        }),
    }
}

/// What the field shows for `strip`: where it goes, and — for outputs the interface does
/// not have — that it plays on the master instead (the warning's words, for its tip).
pub fn value(app: &CantusApp, strip: StripId) -> (String, Option<String>) {
    match current(app.project(), strip) {
        Target::Master => (t("mixer.look.master"), None),
        Target::Strip(o) => (crate::views::route_menu::strip_label(app, o), None),
        Target::Device(d) => {
            let label = output_label(d);
            let channels = app.engine.output_channel_count();
            if d.fits(channels) {
                (label, None)
            } else {
                let short = tf("inserts.out.fallen_short", &[("out", &label)]);
                let tip = tf(
                    "inserts.out.fallen",
                    &[("out", &label), ("n", &channels.to_string())],
                );
                (short, Some(tip))
            }
        }
    }
}

/// The strips routed to outputs this interface does not have (they play on the master).
pub fn fallen(app: &CantusApp) -> usize {
    let channels = app.engine.output_channel_count();
    app.project()
        .strips
        .iter()
        .filter(|s| s.device_out.is_some_and(|d| !d.fits(channels)))
        .count()
}

/// The list as the kit draws it, and which of its rows are taken.
pub fn items(rows: &[Row]) -> (Vec<crate::kit::menu::Item<'_>>, Vec<usize>) {
    use crate::kit::menu::{Check, Item};
    use crate::kit::text::Src;
    let mut taken = Vec::new();
    let items = rows
        .iter()
        .enumerate()
        .map(|(i, r)| match r {
            Row::Band(s) => Item::Band(Src::Str(s)),
            Row::Pick {
                label,
                taken: tk,
                current,
                ..
            } => {
                if tk.is_some() {
                    taken.push(i);
                }
                Item::Action {
                    label: Src::Str(label),
                    check: if *current {
                        Check::Radio(true)
                    } else {
                        Check::Off
                    },
                    shortcut: tk.as_deref(),
                    submenu: false,
                    enabled: true,
                }
            }
        })
        .collect();
    (items, taken)
}

/// Show the list in `ui` (a popup's): the target clicked, if any.
pub fn menu(ui: &mut egui::Ui, app: &CantusApp, strip: StripId) -> Option<Target> {
    let rows = rows(app, strip, app.engine.output_channel_count());
    let (items, taken) = items(&rows);
    let clicked = crate::kit::menu::with_taken_rows(&taken, || {
        crate::kit::widgets::menu_list(ui, &items, 200.0).1.clicked
    })?;
    match rows.get(clicked)? {
        Row::Pick { target, .. } => Some(*target),
        Row::Band(_) => None,
    }
}
