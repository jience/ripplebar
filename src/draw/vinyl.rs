//! A tactile player, clock and notice using the existing Cairo surface.
use super::*;
use crate::hub::clock;
const ORANGE: Rgb = (1., 0.48, 0.17);
const DARK: Rgb = (0.056, 0.053, 0.060);
const PANEL: Rgb = (0.12, 0.12, 0.13);
const METAL: Rgb = (0.315, 0.316, 0.33);

impl Canvas {
    fn recessed(&self, x: f64, y: f64, w: f64, h: f64, r: f64) {
        self.color(WHITE, 0.12);
        self.fill_box(x - 1., y - 1., w + 2., h + 3., r + 1.);
        self.color(DARK, 1.);
        self.fill_box(x, y, w, h, r);
    }
    fn vents(&self, x: f64, y: f64, count: usize) {
        for i in 0..count {
            for j in 0..2 {
                let p = x + i as f64 * 5.;
                let q = y + j as f64 * 5.;
                self.color(WHITE, 0.16);
                self.pill(p, q + 1., 2.8, 2.8);
                self.color(DARK, 1.);
                self.pill(p, q, 2.8, 2.8);
            }
        }
    }
    pub(super) fn key_cap(&self, x: f64, y: f64, w: f64, h: f64, accent: bool) {
        let r = 8.;
        self.recessed(x - 2., y - 2., w + 4., h + 5., r + 2.);
        let high = if accent {
            (1., 0.64, 0.33)
        } else {
            (0.39, 0.39, 0.41)
        };
        let low = if accent {
            (0.96, 0.31, 0.07)
        } else {
            (0.16, 0.16, 0.17)
        };
        self.gradient(
            (x, y),
            (x, y + h),
            &[
                (0., high, 1.),
                (0.5, if accent { ORANGE } else { (0.25, 0.25, 0.27) }, 1.),
                (1., low, 1.),
            ],
        );
        self.fill_box(x, y, w, h, r);
        self.color(WHITE, 0.22);
        self.pill(x + 6., y + 1., w - 12., 1.);
    }
    fn segments(&self, text: &str, x: f64, y: f64, scale: f64) {
        // Bits run clockwise from the top, followed by the centre bar.
        const GLYPH: [u8; 10] = [0x3f, 6, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 7, 0x7f, 0x6f];
        unsafe {
            cairo_save(self.0);
            cairo_translate(self.0, x, y);
            cairo_scale(self.0, scale, scale);
            for ch in text.chars() {
                if ch == ':' {
                    self.color(ORANGE, 1.);
                    self.pill(2., 10., 5., 5.);
                    self.pill(2., 32., 5., 5.);
                    cairo_translate(self.0, 16., 0.);
                    continue;
                }
                let bits = ch.to_digit(10).map_or(0x40, |d| GLYPH[d as usize]);
                for (i, (x, y, vertical)) in [
                    (14., 1., false),
                    (25., 12., true),
                    (25., 36., true),
                    (14., 47., false),
                    (3., 36., true),
                    (3., 12., true),
                    (14., 24., false),
                ]
                .into_iter()
                .enumerate()
                {
                    self.color(ORANGE, if bits & (1 << i) != 0 { 1. } else { 0.10 });
                    cairo_save(self.0);
                    cairo_translate(self.0, x, y);
                    if vertical {
                        cairo_rotate(self.0, FRAC_PI_2);
                    }
                    self.polygon(&[
                        (-10., 0.),
                        (-7., -2.75),
                        (7., -2.75),
                        (10., 0.),
                        (7., 2.75),
                        (-7., 2.75),
                    ]);
                    cairo_restore(self.0);
                }
                cairo_translate(self.0, 36., 0.);
            }
            cairo_restore(self.0);
        }
    }
}
impl View<'_> {
    pub(super) fn deck(&self, c: &Canvas) {
        let s = self.shape;
        let x = CX - s.w / 2.;
        c.gradient(
            (x, 0.),
            (x + 30., s.h),
            &[
                (0., PANEL, 1.),
                (0.16, (0.205, 0.205, 0.216), 1.),
                (1., (0.105, 0.105, 0.115), 1.),
            ],
        );
        c.fill_box(x, 0., s.w, s.h, 0.);
        if s.h > 15. {
            c.color(WHITE, 0.16);
            c.round(x + 1., 2., s.w - 2., s.h - 4., s.radius - 1.);
            unsafe {
                cairo_set_line_width(c.0, 1.);
                cairo_stroke(c.0);
            }
        }
    }
    fn disc(&self, c: &Canvas, t: &Track, x: f64, y: f64, r: f64) {
        c.color(DARK, 1.);
        c.pill(x - r - 3., y - r - 2., 2. * r + 6., 2. * r + 6.);
        c.gradient(
            (x - r, y + r),
            (x + r, y - r),
            &[
                (0., DARK, 1.),
                (0.3, (0.21, 0.21, 0.23), 1.),
                (0.51, (0.024, 0.023, 0.03), 1.),
                (0.73, (0.18, 0.18, 0.20), 1.),
                (1., DARK, 1.),
            ],
        );
        c.pill(x - r, y - r, 2. * r, 2. * r);
        let n = if r > 40. { 28 } else { 6 };
        for i in 0..n {
            c.color(WHITE, if i % 6 == 0 { 0.18 } else { 0.085 });
            c.ring(x, y, r * (0.4 + 0.59 * i as f64 / n as f64), 1., 0.6);
        }
        let a = r * 0.35;
        unsafe {
            cairo_save(c.0);
            cairo_translate(c.0, x, y);
            cairo_new_path(c.0);
            cairo_arc(c.0, 0., 0., a, 0., PI * 2.);
            cairo_clip(c.0);
            if self.motion_enabled() {
                cairo_rotate(c.0, t.elapsed(self.time) * 0.67);
            }
            self.art_tile(c, t, -a, -a, 2. * a);
            cairo_restore(c.0);
        }
        c.color(WHITE, 0.93);
        c.pill(x - 2.5, y - 2.5, 5., 5.);
        c.color(DARK, 1.);
        c.pill(x - 1.4, y - 1.4, 2.8, 2.8);
    }
    pub(super) fn vinyl(&self, c: &Canvas, t: &Track) {
        let x = CX - 220.;
        let ctl = PlayerControls::new(Layout::Vinyl).unwrap();
        c.recessed(x + 14., 15., 190., 185., 18.);
        self.disc(c, t, x + 103., 107., 79.);
        c.color(METAL, 1.);
        c.pill(x + 170., 24., 24., 24.);
        c.color(DARK, 1.);
        c.pill(x + 173., 27., 18., 18.);
        let reach = if t.playing {
            28. + self.fraction(t) * 15.
        } else {
            10.
        };
        let arm = [(x + 182., 36.), (x + 182., 87.), (x + 182. - reach, 118.)];
        unsafe {
            cairo_set_line_width(c.0, 7.);
        }
        c.color(DARK, 0.76);
        c.stroke(&arm);
        unsafe {
            cairo_set_line_width(c.0, 4.2);
        }
        c.color(DIM, 1.);
        c.stroke(&arm);
        c.color(ORANGE, 1.);
        c.pill(x + 178. - reach, 114., 8., 8.);
        c.vents(x + 377., 24., 8);
        c.color(ORANGE, 1.);
        c.pill(x + 224., 24., 6., 6.);
        c.text(
            if t.playing { "STEREO" } else { "PAUSE" },
            x + 239.,
            27.,
            125.,
            11.,
            true,
        );
        c.color(WHITE, 1.);
        self.song_line(c, self.title(t), (x + 221., 60., 198.), 21., false);
        self.subtitle(c, t, (x + 222., 84., 198.), 13., DIM);
        c.recessed(x + 221., 102., 199., 40., 7.);
        let (start, end) = self.times(t);
        let k = if start.len() > 5 {
            0.24
        } else if start.len() > 4 {
            0.3
        } else {
            0.37
        };
        c.segments(&start, x + 226., 122. - 24. * k, k);
        c.color((1., 0.75, 0.5), 1.);
        c.label(&end, (x + 369., 122., 44.), 12., true, 2);
        let f = self.fraction(t);
        for i in 0..19 {
            c.color(
                self.accent(ORANGE),
                if (i as f64) < 19. * f { 1. } else { 0.23 },
            );
            c.fill_box(ctl.seek_x + i as f64 * ctl.seek_w / 19., 115., 3., 14., 0.9);
        }
        self.seek_hint(c, t, ctl.seek_x, ctl.seek_y, ctl.seek_w);
        for (hit, dx, can) in [
            (Hit::Previous, -1., t.can_prev),
            (Hit::Toggle, 0., t.can_pause),
            (Hit::Next, 1., t.can_next),
        ] {
            let px = ctl.center + dx * ctl.gap;
            let primary = hit == Hit::Toggle;
            let py = ctl.y + if self.hot == Some(hit) { 1.5 } else { 0. };
            c.key_cap(px - 29., py - 17., 58., 34., primary);
            c.color(
                if primary { DARK } else { WHITE },
                if can { 1. } else { 0.30 },
            );
            c.transport(hit, px, py, t.playing, 0.91 * self.hover_scale(hit));
        }
    }
    pub(super) fn mini_deck(&self, c: &Canvas, t: &Track) {
        let x = CX - 129.5;
        self.disc(c, t, x + 31., 27., 18.);
        c.color(WHITE, 1.);
        c.text(self.title(t), x + 62., 27., 100., 14., true);
        c.recessed(x + 169., 12., 71., 30., 6.);
        for i in 0..12 {
            let peak = if self.motion_enabled() && t.playing {
                self.time * 4.
            } else {
                0.
            };
            let h = if t.playing {
                4. + 14. * (peak + i as f64 * 0.75).sin().powi(2)
            } else {
                3.
            };
            c.color(ORANGE, 1.);
            c.pill(x + 175. + 5.1 * i as f64, 36. - h, 3., h);
        }
    }
    pub(super) fn vinyl_notice(&self, c: &Canvas, n: &Notice) {
        c.recessed(CX - 165., 14., 330., 60., 12.);
        c.picture(
            self.icon,
            CX - 151.,
            24.,
            40.,
            if n.icon == "demo" {
                Picture::DemoMessage
            } else {
                Picture::Message
            },
        );
        c.color(WHITE, 1.);
        c.text(&n.title, CX - 98., 31., 189., 15., true);
        c.color(DIM, 1.);
        c.text(&n.body, CX - 98., 55., 246., 13., false);
        c.color(ORANGE, 1.);
        c.pill(CX + 109., 28., 5., 5.);
        c.text(n.stamp(), CX + 115., 30., 50., 11., true);
    }
    pub(super) fn vinyl_focus(&self, c: &Canvas) {
        let f = &self.tools.hub.focus;
        c.recessed(82., 55., 201., 96., 12.);
        let time = clock(f.seconds);
        let sc = if time.len() > 5 { 0.91 } else { 1.15 };
        c.glow(178., 100., 119., ORANGE, 0.13);
        c.segments(&time, 95., 104. - 24. * sc, sc);
        c.color(DIM, 1.);
        c.centered(
            &format!("{}  {} min", tr("今日专注"), f.total / 60),
            182.,
            163.,
            198.,
            11.,
            false,
        );
        let done = 1. - (f.seconds as f64 / f.duration().max(1) as f64).min(1.);
        for i in 0..44 {
            let angle = (i as f64 / 43. - 0.5) * 4.62;
            c.color(
                if (i as f64) <= 43. * done {
                    ORANGE
                } else {
                    DIM
                },
                0.91,
            );
            unsafe {
                cairo_set_line_width(c.0, 1.4);
            }
            c.stroke(&[
                (348. + angle.sin() * 51., 105. - angle.cos() * 51.),
                (348. + angle.sin() * 58., 105. - angle.cos() * 58.),
            ]);
        }
        c.gradient(
            (330., 65.),
            (348., 150.),
            &[(0., METAL, 1.), (1., DARK, 1.)],
        );
        c.pill(302., 59., 92., 92.);
        let a = (done - 0.5) * 4.62;
        c.color(ORANGE, 1.);
        unsafe {
            cairo_set_line_width(c.0, 3.);
        }
        c.stroke(&[
            (348. + a.sin() * 32., 105. - a.cos() * 32.),
            (348. + a.sin() * 43., 105. - a.cos() * 43.),
        ]);
        c.color(WHITE, 1.);
        c.centered(
            &format!("{} min", f.duration() / 60),
            348.,
            104.,
            78.,
            13.,
            true,
        );
        c.color(ORANGE, 1.);
        c.centered(
            tr(if f.on_break { "休息" } else { "专注" }),
            348.,
            149.,
            80.,
            12.,
            true,
        );
    }
}
