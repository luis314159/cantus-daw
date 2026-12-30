//! The score with no music to draw yet (round 51, ADR 0202): why there is none and what to
//! do about it, or — while an orchestra's first picture is made — its parts' names, their
//! brackets and their empty staves.

use super::score_paint::{paint_page, Placement, ScoreInk};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit;
use crate::kit::brush::Fill;
use crate::kit::color::{ensure_contrast, with_alpha};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{Style, Tok};
use crate::score::Scope;
use cantus_score::layout::Format;
use egui::{pos2, vec2, Align2, Color32, Rect, Stroke, Ui};

/// Why there is no score, in one line, and under it what to do.
pub(super) fn say(ui: &Ui, r: Rect, title: &'static str, line: Option<&'static str>) {
    let s = Style::current();
    kit::with_brush(ui.painter(), |b| {
        b.register(r, "empty", &[Tok::Well, Tok::Text, Tok::TextDim], &[]);
        b.rect(b.snap_rect(r), Fill::Solid(s.t.well));
        let room = r.shrink2(vec2(s.s(24.0), s.s(8.0)));
        // A line that does not fit its pane in one is written in several.
        let wrap = |words: String, role: Role| -> Vec<String> {
            let wide = |w: &str| text::measure(ui.ctx(), &whole(&s, w, role, s.t.text), s.tk()).x;
            let mut out: Vec<String> = Vec::new();
            for w in words.split(' ') {
                match out.last_mut() {
                    Some(l) if wide(&format!("{l} {w}")) <= room.width() => {
                        l.push(' ');
                        l.push_str(w);
                    }
                    _ => out.push(w.to_string()),
                }
            }
            out
        };
        let mut lines: Vec<(String, Role, f32)> = Vec::new();
        lines.extend(
            wrap(t(title), Role::Title)
                .into_iter()
                .map(|w| (w, Role::Title, s.s(23.0))),
        );
        if let Some(k) = line {
            lines.extend(
                wrap(t(k), Role::Body)
                    .into_iter()
                    .map(|w| (w, Role::Body, s.s(18.0))),
            );
        }
        let tall: f32 = lines.iter().map(|l| l.2).sum();
        let mut y = room.center().y - tall / 2.0;
        for (words, role, h) in lines {
            let ink = if role == Role::Title {
                s.t.text
            } else {
                s.t.text_dim
            };
            let row = Rect::from_min_size(pos2(room.left(), y), vec2(room.width(), h));
            let x = whole(&s, &words, role, ink).policy(Policy::Elide(Elide::End));
            let _ = text::paint(b, row, &x, s.tk());
            y += h;
        }
    });
}

fn whole<'a>(s: &Style, words: &'a str, role: Role, ink: Color32) -> Text<'a> {
    Text::new(words, role, ensure_contrast(ink, s.t.well, 4.5))
        .caps(false)
        .align(Align2::CENTER_CENTER)
}

/// The parts of a score still being drawn: names, brackets and empty staves, at once.
pub(super) fn skeleton(
    app: &mut CantusApp,
    ui: &Ui,
    rect: Rect,
    scope: Scope,
    format: Format,
    (space, pad): (f32, f32),
) {
    let s = Style::current();
    let mut kept = app.score.skeleton.take();
    crate::score_job::staves(app, &mut kept, scope, format);
    let painter = ui.painter().with_clip_rect(rect);
    let pl = Placement {
        origin: rect.min + vec2(pad, pad),
        space,
    };
    if let Some((c, page)) = kept
        .as_ref()
        .and_then(|c| Some((c, c.engraved.pages.first()?)))
    {
        let cells = super::score_margin::cells(app, c, page, &pl, rect, &s);
        super::score_margin::paint(&painter, &cells, None, None, &s);
        let ppp = ui.ctx().pixels_per_point();
        let pale = Stroke::new((0.13 * space).max(1.0 / ppp), with_alpha(s.t.text, 0.3));
        let right = rect.right() - pad;
        for sys in &page.systems {
            for (i, top) in sys.staff_tops.iter().enumerate() {
                let n = sys.tab_lines[i].map_or(5, usize::from).max(2);
                for l in 0..n {
                    let at = pl.at(sys.x0, top + sys.height(i) * l as f32 / (n - 1) as f32);
                    painter.line_segment([at, pos2(right, at.y)], pale);
                }
            }
        }
        let ink = ScoreInk {
            ink: s.t.text,
            selected: s.t.text,
        };
        paint_page(&painter, page, &pl, &ink, &|_| false, rect);
    }
    app.score.skeleton = kept;
}
