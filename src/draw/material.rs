//! Surfaces and navigation shared by the compact player and tool panels.
use super::*;
use crate::{
    hub::Theme,
    tools::{Action, PANEL_PIN_X},
};

pub(super) const INK: Rgb = (0.104, 0.116, 0.202);
pub(super) const SLATE: Rgb = (0.305, 0.319, 0.425);
pub(super) const PURPLE: Rgb = (0.349, 0.271, 0.756);
pub(super) const LAVENDER: Rgb = (0.784, 0.701, 1.);
pub(super) const PLUM: Rgb = (0.185, 0.125, 0.31);

// Existing controls use white washes at low opacity for card fills, solid
// white for labels, and pale saturated colors for status and chart marks.
// Apply the contrast change to ink only, never to thumbnails or cover art.
pub(super) fn light_ink(rgb: Rgb, a: f64) -> (Rgb, f64) {
    if rgb == WHITE {
        return if a <= 0.3 {
            (WHITE, (a * 5.6).min(0.91))
        } else {
            (INK, a)
        };
    }
    if rgb == DIM {
        return (SLATE, a);
    }
    let (r, g, b) = rgb;
    let luminance = 0.213 * r + 0.715 * g + 0.072 * b;
    if luminance < 0.38 || a < 0.28 {
        return (rgb, a);
    }
    let factor = 0.34 / luminance;
    ((r * factor, g * factor, b * factor), a)
}

impl View<'_> {
    pub(super) fn mist(&self) -> bool {
        self.tools.hub.style.theme == Theme::Mist
    }

    pub(super) fn frost_surface(&self, c: &Canvas) {
        let s = self.shape;
        let a = self.opacity * s.opacity;
        c.gradient(
            (CX - s.w / 2., 0.),
            (CX + s.w / 2., s.h),
            &[
                (0., (0.949, 0.923, 1.), a * 0.97),
                (0.46, (0.882, 0.904, 0.995), a * 0.92),
                (1., (1., 0.941, 0.951), a * 0.96),
            ],
        );
    }

    pub(super) fn island_navigation(&self, c: &Canvas, panel: Panel) {
        let hub = &self.tools.hub;
        let mist = self.mist();
        let twin = matches!(self.shape.layout, Layout::Pair(_));
        let raw = Canvas(c.0, false);
        let open = hub.more_cursor.is_some();
        for (action, left, width) in hub.navigation() {
            let (name, selected) = match action {
                Action::Select(p) => (p.tab_label(), !open && panel == p),
                Action::More if open => (tr("更多"), true),
                Action::More if hub.overflow().contains(&panel) => (panel.tab_label(), true),
                Action::More => (tr("更多"), false),
                _ => unreachable!(),
            };
            let hot = (self.hot == Some(Hit::Tool(action))
                || action == Action::Select(Panel::Music)
                    && self.hot == Some(Hit::Tool(Action::ShowPlayer)))
                && hub.style.light_point.is_none_or(|(x, y)| {
                    if self.mode == Mode::Expanded {
                        self.shape.player_header().is_some_and(|(_, top, scale)| {
                            let (_, y) = self.shape.logical(x, y);
                            crate::tools::PANEL_HEADER_Y.contains(&((y - top) / scale))
                        })
                    } else {
                        self.shape.panel_header_contains(x, y)
                    }
                });
            let more = action == Action::More;
            let inset = if more { 14. } else { 0. };
            let x = left + (width - inset) / 2.;
            if mist && selected {
                raw.color(PURPLE, 0.11);
                raw.pill(left + 5., 11., width - 10., 27.);
                raw.color(WHITE, 0.93);
                raw.pill(left + 4., 8., width - 8., 28.);
            } else if twin && selected || hot {
                raw.color(
                    if twin {
                        LAVENDER
                    } else if mist {
                        PURPLE
                    } else {
                        WHITE
                    },
                    if selected { 0.18 } else { 0.10 },
                );
                raw.pill(left + 4., 8., width - 8., 28.);
            }
            let dot = selected && !mist && !twin;
            if dot {
                raw.color(player::JADE, 1.);
                raw.pill(left + 3., 19.5, 5., 5.);
            }
            let ink = match (mist, selected, twin) {
                (true, true, _) => PURPLE,
                (true, false, _) => {
                    if hot {
                        INK
                    } else {
                        SLATE
                    }
                }
                (false, true, true) => LAVENDER,
                (false, _, _) => {
                    if selected || hot {
                        WHITE
                    } else {
                        (0.72, 0.72, 0.78)
                    }
                }
            };
            raw.color(ink, 1.);
            let size = if name.chars().count() >= 7 { 10.8 } else { 13. };
            raw.centered(
                name,
                x + if dot { 2. } else { 0. },
                21.5,
                width - inset - if dot { 14. } else { 7. },
                size,
                selected,
            );
            if more {
                let mid = left + width - 14.;
                let dy = if open { -1.6 } else { 1.6 };
                unsafe {
                    cairo_set_line_width(c.0, 1.5);
                }
                raw.stroke(&[
                    (mid - 3.4, 22. - dy),
                    (mid, 22. + dy),
                    (mid + 3.4, 22. - dy),
                ]);
            }
        }
        let near_pin = hub.style.light_point.is_some_and(|(x, y)| {
            let (x, y) = self.shape.logical(x, y);
            let (px, py) = self.shape.pin_center();
            (x - px).hypot(y - py) < 42.
        });
        if hub.style.hover_panel
            || self.mode == Mode::Expanded
                && (hub.style.pinned || near_pin || self.hot == Some(Hit::Tool(Action::Hold)))
        {
            self.pin_button(c, PANEL_PIN_X, 22.);
        }
        self.settings_button(c);
    }
}
