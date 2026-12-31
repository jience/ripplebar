//! Weather artwork is drawn from the current city report, including night
//! conditions and stale observations. The bottom hills carry the daily range.
use super::*;
use crate::weather::{Status, condition};

impl View<'_> {
    pub(super) fn weather_landscape(
        &self,
        c: &Canvas,
        (x, y, w, h): (f64, f64, f64, f64),
        active: bool,
    ) {
        let weather = &self.tools.hub.weather;
        let Some(report) = &weather.report else {
            return;
        };
        let bright = report.day && report.code <= 3;
        let sky = if !report.day {
            [(0.10, 0.15, 0.36), (0.31, 0.35, 0.57), (0.52, 0.44, 0.65)]
        } else if bright {
            [(0.56, 0.75, 1.), (0.71, 0.85, 1.), (1., 0.90, 0.76)]
        } else {
            [(0.67, 0.76, 0.87), (0.78, 0.84, 0.95), (0.90, 0.94, 1.)]
        };
        unsafe {
            cairo_save(c.0);
            c.round(x, y, w, h, 17.);
            cairo_clip(c.0);
            c.gradient(
                (x, y),
                (x + w, y + h * 0.55),
                &[(0., sky[0], 1.), (0.6, sky[1], 1.), (1., sky[2], 1.)],
            );
            cairo_paint_with_alpha(c.0, 1.);
            let size = w.min(h);
            if bright && report.code <= 2 {
                let cx = x + w * 0.78;
                let cy = y + h * 0.32;
                let radius = size * 0.147;
                c.glow(cx, cy, radius * 2.7, (1., 0.95, 0.66), 0.62);
                c.gradient(
                    (cx, cy - radius),
                    (cx, cy + radius),
                    &[(0., (1., 0.98, 0.78), 1.), (1., (1., 0.80, 0.28), 1.)],
                );
                c.pill(cx - radius, cy - radius, radius * 2., radius * 2.);
                if report.code > 0 {
                    for (dx, dy, scale) in [(0.93, 0.39, 0.10), (0.64, 0.47, 0.115)] {
                        let r = size * scale;
                        let (bx, by) = (x + w * dx, y + h * dy);
                        c.gradient(
                            (bx, by - r),
                            (bx, by + r * 0.6),
                            &[(0., WHITE, 0.92), (1., (0.88, 0.92, 1.), 1.)],
                        );
                        cairo_new_path(c.0);
                        cairo_move_to(c.0, bx - r, by + r * 0.52);
                        cairo_curve_to(
                            c.0,
                            bx - 1.95 * r,
                            by + r * 0.52,
                            bx - 1.9 * r,
                            by - 0.73 * r,
                            bx - 0.93 * r,
                            by - 0.44 * r,
                        );
                        cairo_curve_to(
                            c.0,
                            bx - 0.70 * r,
                            by - 1.5 * r,
                            bx + 0.50 * r,
                            by - 1.5 * r,
                            bx + 0.66 * r,
                            by - 0.45 * r,
                        );
                        cairo_curve_to(
                            c.0,
                            bx + 1.9 * r,
                            by - 0.47 * r,
                            bx + 1.9 * r,
                            by + r * 0.52,
                            bx + 1.20 * r,
                            by + r * 0.52,
                        );
                        c.fill();
                    }
                }
            } else {
                c.sky_icon(
                    report.code,
                    report.day,
                    (x + w * 0.77, y + h * 0.35),
                    size * 0.39,
                );
            }
            cairo_save(c.0);
            cairo_translate(c.0, x, y);
            cairo_scale(c.0, w, h);
            for (y0, y1, y2, y3, color) in [
                (0.79, 0.72, 0.42, 0.72, (0.65, 0.69, 0.82)),
                (0.70, 0.48, 0.86, 0.66, (0.47, 0.63, 0.87)),
                (0.81, 0.90, 0.92, 0.71, (0.33, 0.45, 0.71)),
                (0.88, 0.72, 1.06, 1.13, (0.24, 0.35, 0.61)),
            ] {
                c.color(color, 0.91);
                cairo_new_path(c.0);
                cairo_move_to(c.0, 0., y0);
                cairo_curve_to(c.0, 0.36, y1, 0.58, y2, 1., y3);
                cairo_line_to(c.0, 1., 1.);
                cairo_line_to(c.0, 0., 1.);
                c.fill();
            }
            cairo_restore(c.0);
            if active {
                c.color(WHITE, 0.14);
                cairo_paint_with_alpha(c.0, 1.);
            }
            cairo_restore(c.0);
        }
        let temp = weather.temp(report.temp);
        let temp_size = match temp.chars().count() {
            0..=3 => 37.,
            4 => 29.,
            _ => 22.,
        };
        let left = x + 14.;
        c.color(
            if report.day {
                (0.05, 0.18, 0.33)
            } else {
                WHITE
            },
            1.,
        );
        c.text(&report.city, left, y + h * 0.13, w - 28., 13.5, true);
        c.text(&temp, left - 2., y + h * 0.35, w * 0.54, temp_size, false);
        let label = if weather.status == Status::Stale {
            weather.message()
        } else {
            condition(report.code)
        };
        c.text(label, left, y + h * 0.56, w - 24., 12., false);
        c.color(WHITE, 1.);
        let day = &report.days[0];
        c.text(
            &format!("{}  /  {}", weather.temp(day.high), weather.temp(day.low)),
            left,
            y + h * 0.89,
            w - 22.,
            12.,
            true,
        );
    }
}
