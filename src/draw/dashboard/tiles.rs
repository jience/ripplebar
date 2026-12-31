//! Equal tiles and compact rows use the same metric and focus hit targets.
use super::*;
use crate::dashboard::{Board, Metric};
use crate::weather::{Status, condition};

fn tint(theme: Theme, panel: Panel) -> Rgb {
    match theme {
        Theme::Mist => match panel {
            Panel::Weather | Panel::Transfers => (0.14, 0.34, 0.73),
            Panel::Agenda => (0.72, 0.25, 0.12),
            Panel::Files | Panel::Monitor => (0.08, 0.42, 0.46),
            _ => home::VIOLET,
        },
        Theme::Vinyl => (1., 0.72, 0.47),
        _ => color(panel),
    }
}

fn labels(panel: Panel, metric: &Metric) -> (&str, &str) {
    match panel {
        Panel::Agenda => home::appointment(metric),
        Panel::Focus | Panel::Transfers => (&metric.note, &metric.value),
        _ => (&metric.title, &metric.value),
    }
}

impl View<'_> {
    pub(super) fn dashboard_tiles(&self, c: &Canvas, board: &Board, hot: impl Fn(usize) -> bool) {
        let hub = &self.tools.hub;
        let theme = hub.style.theme;
        let mist = theme == Theme::Mist;
        let ink = if mist { home::INK } else { WHITE };
        let muted = if mist { home::MUTED } else { DIM };
        let compact = board.layout == DashboardLayout::Compact;
        for (i, &panel) in board.visible().iter().enumerate() {
            let (x, y, w, h) = board.rect(i);
            let cy = y + h / 2.;
            let color = tint(theme, panel);
            let radius = if compact { 11. } else { 15. };
            if mist {
                c.gradient(
                    (x, y),
                    (x + w, y + h),
                    &[(0., WHITE, 0.94), (1., WHITE, 0.64)],
                );
            } else if compact {
                c.color(WHITE, 0.075);
            } else {
                c.gradient(
                    (x, y),
                    (x + w, y + h),
                    &[(0., color, 0.16), (1., WHITE, 0.055)],
                );
            }
            c.fill_box(x, y, w, h, radius);
            if hot(i) {
                c.color(color, 0.12);
                c.fill_box(x, y, w, h, radius);
                c.color(color, 0.72);
                c.round(x + 0.75, y + 0.75, w - 1.5, h - 1.5, radius);
                unsafe {
                    cairo_set_line_width(c.0, 1.5);
                    cairo_stroke(c.0);
                }
            }
            let _card = self.card_pass(c, i, panel, (x, y, w, h));
            let metric = self.tools.metric(panel);
            let (title, value) = labels(panel, &metric);
            let button = board.focus_button(i);
            let small = compact && h < 75.;
            let icon_x = x + if small { 19. } else { 24. };
            let left = if let Some((cx, cy, r)) = button {
                let line = if small { 2. } else { 3. };
                c.color(color, 0.2);
                c.ring(cx, cy, r - 1., 1., line);
                c.color(color, 1.);
                c.ring(cx, cy, r - 1., metric.percent.unwrap_or_default(), line);
                self.dashboard_toggle(c, (cx, cy, r), color);
                cx + r + 7.
            } else {
                if panel == Panel::Weather {
                    if let Some(report) = &hub.weather.report {
                        c.sky_icon(
                            report.code,
                            report.day,
                            (icon_x, cy),
                            if small { 24. } else { 32. },
                        );
                    }
                } else {
                    let r = if small { 12. } else { 15. };
                    c.color(color, if mist { 0.095 } else { 0.13 });
                    c.fill_box(icon_x - r, cy - r, r * 2., r * 2., r * 0.65);
                    c.color(color, 1.);
                    c.symbol(panel, icon_x, cy);
                }
                icon_x + if small { 17. } else { 22. }
            };
            let width = x + w - left - 10.;
            let stale = panel == Panel::Weather && hub.weather.status == Status::Stale;
            let outdated = stale.then(|| format!("~{value}"));
            let value = outdated.as_deref().unwrap_or(value);
            let meter = metric
                .percent
                .filter(|_| panel != Panel::Focus && (!small || panel == Panel::Transfers));
            if small {
                let slot = match value.chars().count() {
                    0..=4 => 44.,
                    5 if value.contains(':') => 41.,
                    5..=6 => 55.,
                    _ => 69.,
                };
                let line = cy - if meter.is_some() { 3. } else { 0. };
                c.color(ink, 1.);
                let size = if title.chars().count() > 10 {
                    10.5
                } else {
                    11.5
                };
                c.text(title, left, line, width - slot - 3., size, true);
                c.color(color, 1.);
                c.label(value, (left + width - slot, line, slot), 12., true, 2);
            } else {
                let tall = h > 100.;
                let shift = if tall { 8. } else { 0. };
                let label = if panel == Panel::Weather {
                    hub.weather.report.as_ref().map(|r| {
                        let state = if stale {
                            hub.weather.message()
                        } else {
                            condition(r.code)
                        };
                        format!("{title} · {state}")
                    })
                } else {
                    None
                };
                c.color(muted, 1.);
                c.text(
                    label.as_deref().unwrap_or(title),
                    left,
                    cy - 13. - shift,
                    width,
                    11.5,
                    true,
                );
                c.color(ink, 1.);
                let size = if value.chars().count() > 7 {
                    15.
                } else if tall {
                    26.
                } else {
                    20.
                };
                c.text(value, left, cy + 7., width, size, true);
                if tall && matches!(panel, Panel::Monitor | Panel::Files | Panel::Usage) {
                    c.color(muted, 1.);
                    c.text(&metric.note, left, cy + 33., width, 11., false);
                }
            }
            if let Some(percent) = meter {
                c.home_progress(
                    (left, y + h - if small { 8. } else { 9. }, width),
                    percent,
                    color,
                    ink,
                );
            }
        }
    }
}
