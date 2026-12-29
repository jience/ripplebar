//! Frequency magnitudes from the output monitor, mirrored around the bass band.
use super::*;
use std::f64::consts::TAU;

const TINT: [(f64, Rgb, f64); 4] = [
    (0., (0.42, 0.97, 0.86), 1.),
    (0.28, (0.50, 0.84, 1.), 1.),
    (0.57, (0.68, 0.60, 1.), 1.),
    (1., (1., 0.68, 0.80), 1.),
];

impl View<'_> {
    pub(super) fn spectrum(&self, c: &Canvas, bounds: (f64, f64, f64, f64)) {
        let Some(bands) = &self.tools.hub.style.spectrum else {
            return;
        };
        let (x, y, w, h) = bounds;
        if w < 6. || h < 4. {
            return;
        }
        let level = |u: f64| {
            let index = u.abs().min(1.) * (bands.len() - 1) as f64;
            let i = index as usize;
            let next = (i + 1).min(bands.len() - 1);
            bands[i] + (bands[next] - bands[i]) * index.fract()
        };
        let t = if self.motion_enabled() { self.time } else { 0. };
        let cr = c.0;
        unsafe {
            cairo_save(cr);
            cairo_new_path(cr);
            cairo_rectangle(cr, x, y, w, h);
            cairo_clip(cr);
            cairo_translate(cr, x + w / 2., y + h / 2.);
            cairo_set_line_cap(cr, 1);
            c.gradient((-w / 2., 0.), (w / 2., 0.), &TINT);
            match self.tools.hub.style.spectrum_style.as_str() {
                "wave" => {
                    let points = (w * 0.65).clamp(32., 320.) as usize;
                    for layer in [2., 1., 0.] {
                        let phase = t * if layer == 1. { -2.2 } else { 2.8 } + layer * 2.25;
                        cairo_save(cr);
                        cairo_push_group(cr);
                        cairo_new_path(cr);
                        for i in 0..=points {
                            let f = i as f64 / points as f64;
                            let u = f * 2. - 1.;
                            let power = (level(u) + level(u - 0.055) + level(u + 0.055)) / 3.;
                            let envelope = (PI * f).sin().max(0.).powf(0.82);
                            let wave = 0.79 * (TAU * (2.27 + layer * 0.25) * f + phase).sin()
                                + 0.21 * (TAU * 4.18 * f - phase * 1.31).sin();
                            let y = h * 0.46 * power * envelope * wave * (1. - layer * 0.11);
                            cairo_line_to(cr, w * (f - 0.5), y);
                        }
                        cairo_set_line_width(cr, (h * 0.036).clamp(1., 2.35) * (1. - layer * 0.16));
                        cairo_stroke(cr);
                        cairo_pop_group_to_source(cr);
                        cairo_paint_with_alpha(cr, 1. - layer * 0.29);
                        cairo_restore(cr);
                    }
                }
                "orbit" => {
                    let span = h.min(w);
                    let radius = 0.24 * span;
                    let energy = bands.iter().sum::<f64>() / bands.len() as f64;
                    if w > 1.25 * h {
                        for side in [-1., 1.] {
                            for sign in [-1., 1.] {
                                cairo_new_path(cr);
                                for i in 0..=64 {
                                    let f = i as f64 / 64.;
                                    let x = side * (h * 0.53 + f * (w * 0.5 - h * 0.56));
                                    let y = sign
                                        * level(f)
                                        * (f * PI).sin()
                                        * h
                                        * 0.24
                                        * (TAU * 1.6 * f - 2.7 * t).cos();
                                    cairo_line_to(cr, x, y);
                                }
                                cairo_set_line_width(cr, (span * 0.022).clamp(0.8, 1.6));
                                cairo_stroke(cr);
                            }
                        }
                    }
                    c.gradient((-span * 0.5, 0.), (span * 0.5, 0.), &TINT);
                    let ticks = (span * 0.93).round().clamp(16., 104.) as usize;
                    cairo_new_path(cr);
                    for i in 0..ticks {
                        let f = i as f64 / ticks as f64;
                        let (dy, dx) = (f * TAU - FRAC_PI_2).sin_cos();
                        let outer =
                            radius + span * (0.018 + 0.205 * level(1. - (2. * f - 1.).abs()));
                        cairo_move_to(cr, dx * radius, dy * radius);
                        cairo_line_to(cr, dx * outer, dy * outer);
                    }
                    cairo_set_line_width(cr, (span * 0.017).clamp(0.7, 1.8));
                    cairo_stroke(cr);
                    cairo_arc(cr, 0., 0., radius * (0.67 + 0.15 * energy), 0., TAU);
                    cairo_stroke(cr);
                    cairo_arc(cr, 0., 0., radius * (0.12 + 0.22 * energy), 0., TAU);
                    c.fill();
                }
                _ => {
                    let count = 2 * (w / 11.).round().clamp(2., 48.) as usize + 1;
                    let step = w / count as f64;
                    let weight = (step * 0.54).min(h * 0.15);
                    cairo_new_path(cr);
                    for i in 0..count {
                        let u = i as f64 * 2. / (count - 1) as f64 - 1.;
                        let x = (i as f64 + 0.5) * step - w * 0.5;
                        let len =
                            (h - weight) * 0.48 * level(u) * (0.13 + 0.87 * (u * FRAC_PI_2).cos());
                        cairo_move_to(cr, x, -len.max(0.05));
                        cairo_line_to(cr, x, len.max(0.05));
                    }
                    cairo_set_line_width(cr, weight);
                    cairo_stroke(cr);
                }
            }
            cairo_restore(cr);
        }
    }
}
