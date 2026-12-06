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
            if got.skipped.is_empty() {
                self.set_status(tf("roll_views.emap.done", &[("n", &n)]));
            } else {
                self.set_status(tf(
                    "roll_views.emap.done_skipped",
                    &[("n", &n), ("skipped", &got.skipped.join(", "))],
                ));
            }
        } else {
            self.set_error(t("roll_views.emap.refused"));
        }
        ok
    }
}
