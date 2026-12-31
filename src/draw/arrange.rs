//! Keep the drag label just above the pointer, separate from live values.
use super::*;
use crate::tools::Action;

impl View<'_> {
    pub(super) fn dashboard_overlay(&self, c: &Canvas) {
        let h = &self.tools.hub;
        let state = &self.tools.arrange;
        if h.sharing || h.more_cursor.is_some() {
            return;
        }
        let accent = if self.mist() {
            material::PURPLE
        } else if matches!(self.shape.layout, Layout::Pair(_)) {
            material::LAVENDER
        } else {
            player::JADE
        };
        let paper = if self.mist() { WHITE } else { material::INK };
        let dragging = state.drag.as_ref().filter(|d| d.moving);
        if let Some(drag) = dragging {
            let b = self.tools.dashboard();
            let target = drag.target(&b);
            for (i, &panel) in b.visible().iter().enumerate() {
                let (x, y, w, h) = b.rect(i);
                if panel == drag.source {
                    c.color(paper, 0.59);
                    c.fill_box(x, y, w, h, 12.);
                } else if Some(panel) == target {
                    c.color(accent, 0.18);
                    c.fill_box(x, y, w, h, 12.);
                    c.color(accent, 0.98);
                    c.round(x + 1., y + 1., w - 2., h - 2., 11.);
                    unsafe {
                        cairo_set_line_width(c.0, 1.7);
                        cairo_stroke(c.0);
                    }
                }
            }
            if let Some((x, y)) = drag.point {
                let (cx, cy) = (x.clamp(148., 364.), (y - 21.).clamp(55., 187.));
                c.color((0.05, 0.06, 0.12), 0.18);
                c.pill(cx - 67., cy - 11., 134., 30.);
                c.color(accent, 1.);
                c.pill(cx - 66., cy - 14., 132., 28.);
                c.color(paper, 1.);
                c.symbol(drag.source, cx - 48., cy);
                let msg = if drag.dwell(self.time).is_some() {
                    tr("停留翻页")
                } else {
                    drag.source.title()
                };
                c.centered(msg, cx + 11., cy, 99., 11.5, true);
                if let Some(f) = drag.dwell(self.time) {
                    c.color(accent, 1.);
                    c.pill(CX - 44., 214., 88. * f, 2.5);
                }
            }
        } else if let Some((message, until)) = state.feedback.filter(|(_, until)| {
            *until > self.time
                && !h
                    .style
                    .light_point
                    .is_some_and(|(x, y)| self.shape.panel_header_contains(x, y))
        }) {
            let alpha = if self.motion_enabled() {
                ((until - self.time) / 0.18).min(1.)
            } else {
                1.
            };
            c.color(accent, alpha);
            c.pill(CX - 78., 9., 156., 27.);
            c.color(paper, alpha);
            c.centered(tr(message), CX, 22., 146., 11.5, true);
        } else if let Some(Hit::Tool(Action::Select(panel))) = self.hot {
            // A small handle appears only on a hovered card, never on a tab.
            let Some((x, y)) = h
                .style
                .light_point
                .and_then(|(x, y)| self.shape.panel_coords(x, y))
            else {
                return;
            };
            let board = self.tools.dashboard();
            if board.panels.len() > 1 && board.card_at(x, y) == Some(panel) {
                if let Some(i) = board.visible().iter().position(|&p| p == panel) {
                    let (l, top, w, _) = board.rect(i);
                    c.color(accent, 0.83);
                    for dx in [-5., 0., 5.] {
                        c.pill(l + w / 2. + dx - 1.2, top + 2.6, 2.4, 2.4);
                    }
                }
            }
        }
    }
}
