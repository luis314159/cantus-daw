//! r45:roll-views — a Cubase Expression Map onto a hosted instrument's track (ADR 0172): its
//! slots become the track's technique map (`SetTechMap`) and its remote keys the live
//! key-switch zone (`SetTrackScore`), one undo step; what could not be mapped is said.

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use cantus_core::{Command, TrackId};
use std::path::Path;

impl CantusApp {
    /// *Import Expression Map…*: the file dialog, then the import.
    pub fn import_expression_map(&mut self, track: TrackId) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Expression Map", &["expressionmap"])
            .pick_file()
        {
            self.import_expression_map_from(track, &path);
        }
    }

    /// Import `path` onto `track`; `false` (with the reason on the status line) when it could
    /// not be read or stored.
    pub fn import_expression_map_from(&mut self, track: TrackId, path: &Path) -> bool {
        let text = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                self.set_error(tf("roll_views.emap.unreadable", &[("why", &e.to_string())]));
                return false;
            }
        };
        let got = match cantus_project::expressionmap::read(&text) {
            Ok(g) => g,
            Err(e) => {
                self.set_error(tf("roll_views.emap.unreadable", &[("why", &e)]));
                return false;
            }
        };
        let Some(mut st) = self.project().track(track).map(|t| t.score.clone()) else {
            return false;
        };
        let mut commands = vec![Command::SetTechMap {
            track,
            map: Some(Box::new(got.map.clone())),
        }];
        if got.live.is_some() {
            st.live = got.live.clone();
            commands.push(Command::SetTrackScore {
                track,
                settings: st,
            });
        }
        let ok = self.exec(Command::Batch {
            label_key: "roll_views.emap.cmd".into(),
            commands,
        });
        if ok {
            let n = got.map.entries.len().to_string();
            let done = tf("roll_views.emap.done", &[("n", &n)]);
            self.set_status(done.clone());
            // fix-ui (review C-3): what was left out or kept without something, a line per
            // reason with its count, on a card (the status line says how many came in).
            let lines = left_out_lines(&got.left_out);
            if !lines.is_empty() {
                self.piano_roll.paste_report = Some(crate::views::piano_roll::tech::PasteReport {
                    title: done,
                    body: lines.join("\n"),
                    mark: None,
                    at: std::time::Instant::now(),
                });
            }
        } else {
            self.set_error(t("roll_views.emap.refused"));
        }
        ok
    }
}

/// fix-ui (review C-3) — an Expression Map's slots left out or kept without something: one
/// line per reason, its count and its slots' names (combined articulations, a full map, a
/// channel switch, a pressure or pitch-bend message).
/// A reason a slot was left out: its words' key and the test for it.
type Reason = (
    &'static str,
    fn(&cantus_project::expressionmap::Skip) -> bool,
);

pub fn left_out_lines(left: &[cantus_project::expressionmap::LeftOut]) -> Vec<String> {
    use cantus_project::expressionmap::Skip;
    let mut out = Vec::new();
    let reasons: [Reason; 4] = [
        ("roll_views.emap.left.combined", |w| {
            matches!(w, Skip::Combined)
        }),
        ("roll_views.emap.left.full", |w| matches!(w, Skip::Full)),
        ("roll_views.emap.left.channel", |w| {
            matches!(w, Skip::Channel { .. })
        }),
        ("roll_views.emap.left.unsendable", |w| {
            matches!(w, Skip::Unsendable { .. })
        }),
    ];
    for (key, is) in reasons {
        let mut slots: Vec<&str> = left
            .iter()
            .filter(|l| is(&l.why))
            .map(|l| l.slot.as_str())
            .collect();
        slots.dedup();
        if slots.is_empty() {
            continue;
        }
        out.push(tf(
            key,
            &[("n", &slots.len()), ("slots", &slots.join(", "))],
        ));
    }
    out
}

#[cfg(test)]
mod left_out_tests {
    use super::*;
    use cantus_project::expressionmap::{LeftOut, Skip};

    #[test]
    fn each_reason_is_a_line_with_its_count() {
        let l = |slot: &str, why| LeftOut {
            slot: slot.into(),
            why,
        };
        let lines = left_out_lines(&[
            l("Pizz + Stacc", Skip::Combined),
            l("Legato + Vib", Skip::Combined),
            l("Harmonics", Skip::Channel { channel: 2 }),
            l("Trill", Skip::Unsendable { status: 0xE }),
        ]);
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert!(
            lines[0].contains('2') && lines[0].contains("Pizz + Stacc"),
            "{lines:?}"
        );
        assert!(lines[1].contains("Harmonics"), "{lines:?}");
        assert!(lines[2].contains("Trill"), "{lines:?}");
        assert!(left_out_lines(&[]).is_empty());
    }
}
