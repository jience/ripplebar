//! Frequency magnitudes from the output monitor, mirrored around the bass band.
use super::*;
use std::f64::consts::TAU;

const TINT: [(f64, Rgb, f64); 4] = [
    (0., (0.42, 0.97, 0.86), 1.),
    (0.28, (0.50, 0.84, 1.), 1.),
    (0.57, (0.68, 0.60, 1.), 1.),
    (1., (1., 0.68, 0.80), 1.),
];

impl Canvas {
    fn spectrum_tint(&self, w: f64, alpha: f64) {
        self.gradient(
            (-w / 2., 0.),
            (w / 2., 0.),
            &TINT.map(|(stop, rgb, _)| (stop, rgb, alpha)),
        );
    }

    fn particles(&self, w: f64, h: f64, level: impl Fn(f64) -> f64, t: f64, lite: bool) {
        // Stable phases let dots follow their band without per-frame randomness.
        // Batch one fill per depth, with just the bright core in lightweight mode.
        let count = (w / if lite { 5. } else { 4. }).round().clamp(5., 96.) as usize;
        for layer in (0..if lite { 1 } else { 3 }).rev() {
            let d = layer as f64;
            self.spectrum_tint(w, 1. - 0.32 * d);
            unsafe {
                cairo_new_path(self.0);
                for i in 0..count {
                    let u = (i as f64 + 0.5 + d * 0.16) * 2. / count as f64 - 1.;
                    let power = level(u).sqrt() * (1. - 0.7 * u * u);
                    let phase = i as f64 * 2.4 + d * 1.9;
                    let (dy, dx) = (phase + t * (1.2 + 0.6 * phase.cos())).sin_cos();
                    let crest = 0.14 * (7. * u - t * 1.8).sin();
                    let x = w * u * 0.49 + power * dx * (0.9 + d);
                    let y = h * (0.04 + power * (crest + (0.095 + d * 0.1) * dy));
                    let r = (0.46 + 1.46 * power) * (1. - 0.21 * d);
                    cairo_move_to(self.0, x + r, y);
                    cairo_arc(self.0, x, y, r, 0., TAU);
                }
                self.fill();
            }
        }
    }

    fn liquid_wave(&self, w: f64, h: f64, bands: &[f64; 32], t: f64, lite: bool) {
        // Two translucent ribbons. The adjacent bands set the thickness and
        // displacement, so even the moving layers flatten out in silence.
        let energy: [f64; 8] =
            std::array::from_fn(|i| (bands[i * 4..][..4].iter().sum::<f64>() * 0.25).sqrt());
        for back in [true, false] {
            if back && lite {
                continue;
            }
            let phase = if back { 2.5 + 1.65 * t } else { -2.1 * t };
            let base = h * 0.04;
            // Mirror all eight groups and reserve an extra point at either
            // end for the taper, so the highest frequencies remain visible.
            let mut ribbon = [[base; 2]; 18];
            for (i, point) in ribbon[1..17].iter_mut().enumerate() {
                let band = i as f64 - 7.5;
                let u = band / 8.5;
                let size = h * energy[band.abs() as usize] * (1. - u * u).sqrt();
                let center = base + size * 0.24 * (6.7 * u + phase).sin();
                let width = size * (0.14 + 0.06 * (11. * u - phase).cos());
                *point = [center - width, center + width];
            }
            unsafe {
                cairo_new_path(self.0);
                cairo_move_to(self.0, -w / 2., base);
                // Follow the upper edge and return along the lower one.
                // Shared tangents keep adjacent curves smooth at every band.
                for edge in 0..2 {
                    if edge == 1 {
                        ribbon.reverse();
                    }
                    let dx = if edge == 0 { w / 18. } else { -w / 18. };
                    let mut previous = base;
                    for (i, pair) in ribbon.iter().enumerate() {
                        let x = (i as f64 - 8.5) * dx;
                        let y = pair[edge];
                        let next = ribbon.get(i + 1).map_or(base, |p| p[edge]);
                        cairo_curve_to(
                            self.0,
                            x - dx / 6.,
                            y + (previous - y) / 6.,
                            x + dx / 6.,
                            y + (next - y) / 6.,
                            x + dx / 2.,
                            (y + next) / 2.,
                        );
                        previous = y;
                    }
                }
                cairo_close_path(self.0);
                self.spectrum_tint(if back { -w } else { w }, if back { 0.28 } else { 0.62 });
                cairo_fill_preserve(self.0);
                self.spectrum_tint(if back { -w } else { w }, if back { 0.65 } else { 1. });
                cairo_set_line_width(self.0, if back { 0.8 } else { 1.25 });
                cairo_stroke(self.0);
            }
        }
    }
}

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
            match self.tools.hub.style.spectrum_style.as_str() {
                "particles" => c.particles(w, h, level, t, self.tools.hub.style.lite),
                "liquid" => c.liquid_wave(w, h, bands, t, self.tools.hub.style.lite),
                "wave" => {
                    c.spectrum_tint(w, 1.);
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
                    c.spectrum_tint(w, 1.);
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
                    c.spectrum_tint(w, 1.);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(
        style: &str,
        bands: Option<[f64; 32]>,
        time: f64,
        animate: bool,
        lite: bool,
    ) -> Vec<u32> {
        let mut tools = Tools::default();
        tools.hub.style.spectrum = bands;
        tools.hub.style.spectrum_style = style.into();
        tools.hub.style.lite = lite;
        let mode = Mode::Expanded;
        let view = View {
            mode,
            tools: &tools,
            shape: Shape::presented(mode, tools.hub.layout(mode, true)),
            animate,
            time,
            pulse: None,
            opacity: 1.,
            track: None,
            cover: None,
            notice: None,
            chat_badge: None,
            indicator: None,
            icon: None,
            drag: None,
            volume_drag: None,
            glow: 0.,
            hot: None,
        };
        unsafe extern "C" {
            fn cairo_surface_flush(surface: Ptr);
            fn cairo_image_surface_get_data(surface: Ptr) -> *const u32;
        }
        unsafe {
            let surface = cairo_image_surface_create(0, 332, 68);
            let cr = cairo_create(surface);
            view.spectrum(&Canvas(cr, false), (0., 0., 332., 68.));
            cairo_surface_flush(surface);
            let pixels =
                std::slice::from_raw_parts(cairo_image_surface_get_data(surface), 332 * 68)
                    .to_vec();
            cairo_destroy(cr);
            cairo_surface_destroy(surface);
            pixels
        }
    }

    #[test]
    fn spectra_follow_the_bands_without_faking_motion_in_silence() {
        for style in ["particles", "liquid"] {
            let render = |bands, time| frame(style, bands, time, true, false);
            assert!(render(None, 0.).iter().all(|&pixel| pixel == 0));
            let silence = render(Some([0.; 32]), 0.);
            assert!(silence == render(Some([0.; 32]), 1.));
            for i in 0..32 {
                let mut bands = [0.; 32];
                bands[i] = 1.;
                assert!(
                    silence != render(Some(bands), 0.),
                    "{style} ignored band {i}"
                );
            }
        }
    }

    #[test]
    fn reduced_motion_freezes_only_the_decorative_layers() {
        for style in ["particles", "liquid"] {
            let bands = Some(crate::spectrum::demo(1.));
            assert!(frame(style, bands, 0., true, false) != frame(style, bands, 1., true, false));
            for (animate, lite) in [(false, false), (true, true)] {
                let still = frame(style, bands, 0., animate, lite);
                assert!(still == frame(style, bands, 1., animate, lite));
                assert!(still != frame(style, Some([0.; 32]), 1., animate, lite));
            }
        }
    }
}
