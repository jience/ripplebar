//! Adaptive and light home dashboards share the same live widget data.
use super::*;
use crate::dashboard::{Board, Metric, dial_radius};
use crate::tools::Action;
use crate::weather::{Status, condition};

pub(super) const INK: Rgb = (0.10, 0.12, 0.22);
pub(super) const MUTED: Rgb = (0.32, 0.35, 0.48);
pub(super) const VIOLET: Rgb = (0.39, 0.31, 0.80);
const MINT: Rgb = (0.51, 0.96, 0.83);
const LILAC: Rgb = (0.80, 0.74, 1.);
type Bounds = (f64, f64, f64, f64);

// Shell formats local appointments as "HH:MM  title". Use only the
// privacy-filtered metric. Countdown and untimed rows keep their own labels.
pub(super) fn appointment(m: &Metric) -> (&str, &str) {
    if let Some((time, title)) = m.note.trim_start_matches("□ ").split_once("  ") {
        let bytes = time.as_bytes();
        if bytes.len() == 5
            && bytes[2] == b':'
            && bytes.iter().filter(|b| b.is_ascii_digit()).count() == 4
        {
            return (title, time);
        }
    }
    (&m.note, &m.value)
}

impl View<'_> {
    pub(super) fn home_cards(
        &self,
        c: &Canvas,
        b: &Board,
        companion: bool,
        hot: impl Fn(usize) -> bool,
    ) {
        let mist = self.tools.hub.style.theme == Theme::Mist;
        let count = b.visible().len();
        let top = if companion { (count - 1).max(1) } else { 0 };
        if companion {
            let (x, y, _, h) = b.rect(0);
            c.home_banner((x, y, 352., h));
        }
        for (i, &panel) in b.visible().iter().enumerate() {
            let rect @ (x, y, w, h) = b.rect(i);
            let metric = self.tools.metric(panel);
            let active = hot(i);
            let large = !companion && (i == 0 || count == 2);
            let accent = match (mist, panel) {
                (true, Panel::Agenda) => (0.77, 0.29, 0.16),
                (true, Panel::Transfers) => (0.13, 0.36, 0.76),
                (true, _) => VIOLET,
                (false, Panel::Transfers) => weather::SKY,
                _ => color(panel),
            };
            if mist {
                if i != 3 {
                    let height = if count == 4 && i == 2 { 2. * h + 6. } else { h };
                    c.glass_card((x, y, w, height));
                } else {
                    c.color(MUTED, 0.16);
                    c.pill(x + 12., y - 3.5, w - 24., 1.);
                }
            } else if !companion && i > 1 {
                c.color(WHITE, 0.13);
                c.pill(x + 3., y - 3.5, w - 6., 1.);
            }
            if active {
                c.color(accent, if mist { 0.09 } else { 0.13 });
                c.fill_box(x, y, w, h, 14.);
            }
            let _card = self.card_pass(c, i, panel, rect);
            if i < top {
                self.banner_value(c, rect, panel, &metric, i == 1);
            } else if large && panel == Panel::Weather && mist {
                self.weather_landscape(c, rect, active);
            } else if let Some(button) = b.focus_button(i) {
                if large {
                    c.focus_dial(rect, &metric, mist);
                } else {
                    let (cx, cy, r) = button;
                    c.color(VIOLET, 0.14);
                    c.ring(cx, cy, r - 1., 1., 3.);
                    c.color(VIOLET, 1.);
                    c.ring(cx, cy, r - 1., metric.percent.unwrap_or_default(), 3.);
                    c.color(MUTED, 1.);
                    c.text(&metric.note, x + 50., cy, w - 138., 11., true);
                    c.color(INK, 1.);
                    c.label(
                        &metric.value,
                        (x + w - 88., cy, 78.),
                        if metric.value.len() > 5 { 18. } else { 22. },
                        true,
                        2,
                    );
                }
                self.dashboard_toggle(c, button, if mist { VIOLET } else { MINT });
            } else if large {
                self.home_feature(c, rect, panel, &metric, accent);
            } else {
                self.home_row(c, rect, panel, &metric, accent);
            }
        }
    }

    pub(super) fn dashboard_toggle(&self, c: &Canvas, (cx, cy, r): (f64, f64, f64), tint: Rgb) {
        if self.hot == Some(Hit::Tool(Action::ToggleFocus)) {
            c.color(tint, 0.17);
            c.pill(cx - r, cy - r, 2. * r, 2. * r);
        }
        c.color(tint, 1.);
        if self.tools.hub.focus.running {
            for dx in [-4., 1.3] {
                c.fill_box(cx + dx, cy - 4., 2.7, 8., 1.);
            }
        } else {
            c.polygon(&[(cx - 3., cy - 5.), (cx + 5., cy), (cx - 3., cy + 5.)]);
        }
    }

    fn home_feature(&self, c: &Canvas, (x, y, w, h): Bounds, p: Panel, m: &Metric, accent: Rgb) {
        let mist = self.tools.hub.style.theme == Theme::Mist;
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        if !mist {
            c.glow(cx, cy, 100., accent, 0.12);
        }
        let text = if mist { INK } else { WHITE };
        if p == Panel::Monitor && w > 300. {
            let sample = self.tools.monitor.last();
            let memory = sample.memory.map(|(used, total)| used / total);
            for (x, title, ratio) in [
                (cx - 80., "CPU", sample.cpu),
                (cx + 80., tr("内存"), memory),
            ] {
                c.color(accent, 0.17);
                c.ring(x, cy, 50., 1., 5.);
                c.color(accent, 1.);
                c.ring(x, cy, 50., ratio.unwrap_or_default(), 5.);
                c.centered(title, x, cy - 15., 86., 12., true);
                c.color(text, 1.);
                let value = ratio.map_or_else(|| "—".into(), |v| format!("{:.0}%", 100. * v));
                c.centered(&value, x, cy + 10., 90., 23., true);
            }
            return;
        }
        c.color(accent, 1.);
        if let Some(r) = self
            .tools
            .hub
            .weather
            .report
            .as_ref()
            .filter(|_| p == Panel::Weather)
        {
            c.sky_icon(r.code, r.day, (cx, cy - 42.), 35.);
        } else {
            c.symbol(p, cx, cy - 42.);
        }
        c.color(accent, 1.);
        c.centered(&m.title, cx, cy - 16., w - 14., 12., true);
        c.color(text, 1.);
        let size = if m.value.chars().count() > 6 {
            18.
        } else {
            27.
        };
        c.centered(&m.value, cx, cy + 9., w - 14., size, true);
        c.color(if mist { MUTED } else { DIM }, 1.);
        c.centered(&m.note, cx, cy + 34., w - 14., 11., false);
        if let Some(v) = m.percent {
            c.home_progress((cx - 46., cy + 51., 92.), v, accent, text);
        }
    }

    fn home_row(&self, c: &Canvas, (x, y, w, h): Bounds, p: Panel, m: &Metric, accent: Rgb) {
        let mist = self.tools.hub.style.theme == Theme::Mist;
        let text = if mist { INK } else { WHITE };
        let dim = if mist { MUTED } else { DIM };
        let cy = y + h * 0.5;
        let ix = x + if mist { 22. } else { 17. };
        let left = ix + 23.;
        let right = x + w - if mist { 12. } else { 6. };
        let width = right - left;
        if let Some(r) = self
            .tools
            .hub
            .weather
            .report
            .as_ref()
            .filter(|_| p == Panel::Weather)
        {
            let weather = &self.tools.hub.weather;
            c.sky_icon(r.code, r.day, (ix, cy), 31.);
            c.color(text, 1.);
            c.text(&m.title, left, cy - 8., width - 60., 13., true);
            c.label(
                &m.value,
                (right - 60., cy, 60.),
                if m.value.len() > 5 { 17. } else { 22. },
                false,
                2,
            );
            c.color(dim, 1.);
            c.text(
                if weather.status == Status::Stale {
                    weather.message()
                } else {
                    condition(r.code)
                },
                left,
                cy + 9.,
                width - 60.,
                10.5,
                false,
            );
            return;
        }
        if w < 300. {
            c.color(accent, if mist { 0.11 } else { 0.17 });
            c.fill_box(ix - 13., cy - 13., 26., 26., 8.);
        }
        c.color(accent, 1.);
        c.symbol(p, ix, cy);
        let (title, value) = match p {
            Panel::Agenda => appointment(m),
            Panel::Transfers => (m.note.as_str(), m.value.as_str()),
            _ => (m.title.as_str(), m.value.as_str()),
        };
        let single = p == Panel::Agenda || p == Panel::Transfers && m.percent.is_none();
        let line = if single { cy } else { cy - 7. };
        let slot = match value.chars().count() {
            0..=4 => 42.,
            5 if value.contains(':') => 45.,
            5..=6 => 56.,
            _ => 76.,
        };
        c.color(text, 1.);
        c.text(
            title,
            left,
            line,
            width - slot,
            if title.chars().count() > 10 {
                12.
            } else {
                12.5
            },
            true,
        );
        c.color(accent, 1.);
        c.label(value, (right - slot, line, slot), 12.5, true, 2);
        if p == Panel::Transfers {
            if let Some(v) = m.percent {
                c.home_progress(
                    (left, cy + 6., width),
                    v,
                    if mist { (0.34, 0.59, 0.98) } else { accent },
                    text,
                );
            }
        } else if !single {
            c.color(dim, 1.);
            c.text(&m.note, left, cy + 9., width, 10.5, false);
        }
    }

    fn banner_value(&self, c: &Canvas, (x, y, w, h): Bounds, p: Panel, m: &Metric, right: bool) {
        let cy = y + h * 0.5;
        if p == Panel::Weather {
            if let Some(r) = &self.tools.hub.weather.report {
                let cx = x + w * 0.5;
                c.sky_icon(r.code, r.day, (cx, cy - 19.), 34.);
                c.color(WHITE, 1.);
                let value = if self.tools.hub.weather.status == Status::Stale {
                    format!("~{}", m.value)
                } else {
                    m.value.clone()
                };
                c.centered(&value, cx, cy + 14., w - 12., 24., false);
                return;
            }
        }
        if right {
            c.color(LILAC, 1.);
            c.centered(&m.title, x + w / 2., cy - 16., w - 12., 12., true);
            c.color(WHITE, 1.);
            c.centered(&m.value, x + w / 2., cy + 10., w - 12., 20., true);
            return;
        }
        let (title, value) = if p == Panel::Agenda {
            appointment(m)
        } else {
            (m.title.as_str(), m.value.as_str())
        };
        c.color(LILAC, 1.);
        c.symbol(p, x + 23., cy - 20.);
        c.color(WHITE, 1.);
        c.text(title, x + 40., cy - 20., w - 48., 14., true);
        let secondary = if p == Panel::Agenda {
            if value != m.value {
                format!("{} {}", m.value.trim_end_matches(" min"), tr("分钟后"))
            } else {
                String::new()
            }
        } else {
            m.note.clone()
        };
        let size = if value.chars().count() > 6 { 21. } else { 32. };
        c.text(value, x + 15., cy + 15., 105., size, false);
        c.color(LILAC, 1.);
        c.text(&secondary, x + 121., cy + 21., w - 128., 11.5, false);
    }
}

impl Canvas {
    pub(super) fn home_progress(&self, (x, y, w): (f64, f64, f64), v: f64, accent: Rgb, text: Rgb) {
        self.color(text, 0.15);
        self.pill(x, y, w, 3.5);
        self.color(accent, 1.);
        self.pill(x, y, w * v.clamp(0., 1.), 3.5);
    }

    fn glass_card(&self, (x, y, w, h): Bounds) {
        self.color(INK, 0.055);
        self.fill_box(x, y + 3., w, h, 17.);
        self.gradient(
            (x, y),
            (x + w, y + h),
            &[(0., WHITE, 0.91), (1., WHITE, 0.62)],
        );
        self.fill_box(x, y, w, h, 17.);
        self.color(WHITE, 0.8);
        self.round(x, y, w, h, 17.);
        unsafe {
            cairo_set_line_width(self.0, 0.7);
            cairo_stroke(self.0);
        }
    }

    fn focus_dial(&self, (x, y, w, h): Bounds, metric: &Metric, mist: bool) {
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let r = dial_radius(w, h);
        let done = metric.percent.unwrap_or_default().clamp(0., 1.);
        let tint = if mist { VIOLET } else { MINT };
        if !mist {
            self.glow(cx, cy, r * 1.65, (0.16, 0.92, 0.75), 0.12);
        }
        self.color(tint, 0.14);
        self.ring(cx, cy, r, 1., 4.);
        self.color(tint, 1.);
        self.ring(cx, cy, r, done, 4.);
        for i in 0..60 {
            let f = f64::from(i) / 60.;
            let major = i % 5 == 0;
            let (dx, dy) = (f * 2. * PI).sin_cos();
            let outer = r - 6.;
            let inner = outer - if major { 6.5 } else { 3. };
            self.color(tint, if f <= done { 0.94 } else { 0.29 });
            unsafe {
                cairo_set_line_width(self.0, if major { 1.2 } else { 0.8 });
            }
            self.stroke(&[
                (cx + dx * inner, cy - dy * inner),
                (cx + dx * outer, cy - dy * outer),
            ]);
        }
        let (dx, dy) = (done * 2. * PI).sin_cos();
        let (ex, ey) = (cx + r * dx, cy - r * dy);
        self.glow(ex, ey, 18., tint, 0.38);
        self.color(WHITE, 1.);
        self.pill(ex - 3.4, ey - 3.4, 6.8, 6.8);
        self.color(tint, 1.);
        self.centered(&metric.note, cx, cy - r * 0.4, r * 1.32, 11., true);
        self.color(if mist { INK } else { WHITE }, 1.);
        self.centered(
            &metric.value,
            cx,
            cy,
            r * 1.54,
            r * if metric.value.len() > 5 { 0.39 } else { 0.48 },
            false,
        );
    }

    fn home_banner(&self, (x, y, w, h): Bounds) {
        self.gradient(
            (x, y),
            (x + w, y + h),
            &[
                (0., (0.25, 0.21, 0.34), 1.),
                (0.55, (0.21, 0.18, 0.31), 1.),
                (1., (0.31, 0.33, 0.46), 1.),
            ],
        );
        self.round(x, y, w, h, 19.);
        unsafe {
            cairo_save(self.0);
            cairo_clip(self.0);
            cairo_paint_with_alpha(self.0, 1.);
            self.glow(x + w * 0.8, y + h, 124., (0.68, 0.61, 1.), 0.16);
            self.color(LILAC, 0.18);
            cairo_set_line_width(self.0, 0.65);
            for i in 0..14 {
                let f = f64::from(i) / 13.;
                cairo_new_path(self.0);
                cairo_move_to(self.0, x + w * 0.43, y + h * 1.24);
                cairo_curve_to(
                    self.0,
                    x + w * (0.64 - f * 0.05),
                    y + h * (0.91 - f * 1.3),
                    x + w * 0.66,
                    y + h * (0.42 + f * 0.35),
                    x + w * 0.80,
                    y + h * (0.90 - f * 0.54),
                );
                cairo_curve_to(
                    self.0,
                    x + w * 0.9,
                    y + h * (1.07 - f * 0.44),
                    x + w * 0.99,
                    y + h * (0.96 - f * 0.21),
                    x + w * 1.05,
                    y + h * 0.72,
                );
                cairo_stroke(self.0);
            }
            cairo_restore(self.0);
        }
    }
}
