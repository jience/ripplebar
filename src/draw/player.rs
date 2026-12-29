//! Adaptive music and focus views. All labels use Pango, including the moving title.
use super::*;
use crate::hub::clock;

pub(super) const JADE: Rgb = (0.44, 0.94, 0.81);
pub(super) const CREAM: Rgb = (1., 0.94, 0.83);
const NIGHT: Rgb = (0.016, 0.023, 0.05);

impl Canvas {
    pub(super) fn gradient(&self, from: (f64, f64), to: (f64, f64), stops: &[(f64, Rgb, f64)]) {
        unsafe {
            let pattern = cairo_pattern_create_linear(from.0, from.1, to.0, to.1);
            for &(offset, (r, g, b), alpha) in stops {
                cairo_pattern_add_color_stop_rgba(pattern, offset, r, g, b, alpha);
            }
            cairo_set_source(self.0, pattern);
            cairo_pattern_destroy(pattern);
        }
    }
    pub(super) fn fill_box(&self, x: f64, y: f64, w: f64, h: f64, r: f64) {
        self.round(x, y, w, h, r);
        self.fill();
    }
    pub(super) fn cover(&self, art: &Art, bounds: (f64, f64, f64, f64), radius: f64, anchor: f64) {
        let (x, y, w, h) = bounds;
        unsafe {
            let iw = gdk_pixbuf_get_width(art.pixbuf) as f64;
            let ih = gdk_pixbuf_get_height(art.pixbuf) as f64;
            let scale = (w / iw).max(h / ih);
            cairo_save(self.0);
            self.round(x, y, w, h, radius);
            cairo_clip(self.0);
            cairo_translate(
                self.0,
                x + (w - scale * iw) * anchor,
                y + (h - scale * ih) * 0.5,
            );
            cairo_scale(self.0, scale, scale);
            cairo_set_source_surface(self.0, art.surface(), 0., 0.);
            cairo_paint_with_alpha(self.0, 1.);
            cairo_restore(self.0);
        }
    }
    pub(super) fn transport(&self, hit: Hit, x: f64, y: f64, playing: bool, scale: f64) {
        unsafe {
            cairo_save(self.0);
            cairo_translate(self.0, x, y);
            let direction = if hit == Hit::Previous { -1. } else { 1. };
            cairo_scale(self.0, scale * direction, scale);
            match hit {
                Hit::Toggle if playing => {
                    for pos in [-6.5, 1.7] {
                        self.fill_box(pos, -8., 4.8, 16., 1.5);
                    }
                }
                Hit::Toggle => self.polygon(&[(-5., -8.), (8., 0.), (-5., 8.)]),
                _ => {
                    self.polygon(&[(-7., -7.), (4.5, 0.), (-7., 7.)]);
                    self.pill(4.5, -7.4, 2.6, 14.8);
                }
            }
            cairo_restore(self.0);
        }
    }
}
impl View<'_> {
    pub(super) fn motion_enabled(&self) -> bool {
        self.animate && !self.tools.hub.style.lite
    }
    pub(super) fn hover_scale(&self, hit: Hit) -> f64 {
        if self.hot != Some(hit) || !self.motion_enabled() {
            return 1.;
        }
        let style = &self.tools.hub.style;
        let u = ((self.time - style.hover_at) * style.speed / 0.13).clamp(0., 1.);
        1. + 0.065 * (1. - (1. - u).powi(3))
    }
    pub(super) fn dissolve_cover(&self, c: &Canvas, draw: impl FnOnce(&Art)) {
        let style = &self.tools.hub.style;
        if let Some(previous) = style
            .previous_cover
            .as_ref()
            .filter(|_| self.motion_enabled())
        {
            let f = ((self.time - style.cover_at) * style.speed / 0.27).clamp(0., 1.);
            if f < 1. {
                unsafe {
                    cairo_push_group(c.0);
                }
                draw(previous);
                unsafe {
                    cairo_pop_group_to_source(c.0);
                    cairo_paint_with_alpha(c.0, 1. - f * f * (3. - 2. * f));
                }
            }
        }
    }
    pub(super) fn art_tile(&self, c: &Canvas, t: &Track, x: f64, y: f64, size: f64) {
        if let Some(a) = self.cover {
            c.cover(
                a,
                (x, y, size, size),
                size * 0.21,
                if t.art == "demo" { 0.81 } else { 0.5 },
            );
        } else {
            c.picture(
                None,
                x,
                y,
                size,
                if t.art == "demo" {
                    Picture::Sunset
                } else {
                    Picture::Music
                },
            );
        }
        self.dissolve_cover(c, |old| c.cover(old, (x, y, size, size), size * 0.21, 0.5));
    }
    pub(super) fn title<'b>(&self, t: &'b Track) -> &'b str {
        if t.title.trim().is_empty() {
            tr("正在播放")
        } else {
            &t.title
        }
    }
    pub(super) fn subtitle<'b>(&'b self, t: &'b Track) -> &'b str {
        self.tools
            .hub
            .lyric(t.elapsed(self.time))
            .unwrap_or_else(|| {
                if t.artist.is_empty() {
                    tr("未知艺术家")
                } else {
                    &t.artist
                }
            })
    }
    pub(super) fn song_line(
        &self,
        c: &Canvas,
        title: &str,
        (x, y, width): (f64, f64, f64),
        size: f64,
        serif: bool,
    ) {
        let style = &self.tools.hub.style;
        unsafe {
            let layout = pango_cairo_create_layout(c.0);
            let desc = pango_font_description_from_string(
                if serif { c"Serif Bold" } else { c"Sans Bold" }.as_ptr(),
            );
            pango_font_description_set_absolute_size(desc, size * 1024.);
            pango_layout_set_font_description(layout, desc);
            pango_font_description_free(desc);
            pango_layout_set_single_paragraph_mode(layout, 1);
            pango_layout_set_text(layout, string(title).as_ptr(), -1);
            let (mut w, mut h) = (0, 0);
            pango_layout_get_pixel_size(layout, &mut w, &mut h);
            let over = (w as f64 - width).max(0.);
            let mut offset = 0.;
            if over > 0. && self.motion_enabled() && self.track.is_some_and(|t| t.playing) {
                let travel = ((self.time - style.cover_at) * 26.).rem_euclid(2. * over + 80.);
                offset = (over + 40. - (travel - over - 40.).abs() - 20.).clamp(0., over);
            } else {
                pango_layout_set_width(layout, (width * 1024.) as i32);
                pango_layout_set_ellipsize(layout, 3);
            }
            cairo_save(c.0);
            c.round(x, y - size, width, size * 2., 0.);
            cairo_clip(c.0);
            cairo_move_to(c.0, x - offset, y - h as f64 * 0.5);
            pango_cairo_show_layout(c.0, layout);
            cairo_restore(c.0);
            g_object_unref(layout);
        }
    }
    pub(super) fn fraction(&self, t: &Track) -> f64 {
        self.drag
            .unwrap_or_else(|| {
                if t.length > 0. {
                    t.elapsed(self.time) / t.length
                } else {
                    0.
                }
            })
            .clamp(0., 1.)
    }
    pub(super) fn times(&self, t: &Track) -> (String, String) {
        let elapsed = self
            .drag
            .map_or_else(|| t.elapsed(self.time), |p| p * t.length);
        (
            timestamp(elapsed),
            if t.length > 0. {
                timestamp(t.length)
            } else {
                "--:--".into()
            },
        )
    }
    pub(super) fn player_buttons(
        &self,
        c: &Canvas,
        t: &Track,
        ctl: PlayerControls,
        colors: (Rgb, Rgb, Rgb),
    ) {
        let (text, fill, icon) = colors;
        for (hit, pos, enabled) in [
            (Hit::Previous, -1., t.can_prev),
            (Hit::Toggle, 0., t.can_pause),
            (Hit::Next, 1., t.can_next),
        ] {
            let (x, y) = (ctl.center + pos * ctl.gap, ctl.y);
            let hot = self.hot == Some(hit);
            let alpha = if enabled { 1. } else { 0.33 };
            if hit == Hit::Toggle {
                let r = 20. * self.hover_scale(hit);
                c.color(fill, alpha);
                c.pill(x - r, y - r, r * 2., r * 2.);
                c.color(icon, alpha);
            } else {
                if hot {
                    c.color(text, 0.16);
                    c.pill(x - 18., y - 18., 36., 36.);
                }
                c.color(text, alpha);
            }
            c.transport(hit, x, y, t.playing, self.hover_scale(hit));
        }
    }
    pub(super) fn timeline(&self, c: &Canvas, t: &Track, ctl: PlayerControls, col: Rgb, back: Rgb) {
        let f = self.fraction(t);
        let height = if self.drag.is_some() || matches!(self.hot, Some(Hit::Seek(_))) {
            5.
        } else {
            3.5
        };
        let y = ctl.seek_y - height / 2.;
        c.color(back, 0.30);
        c.pill(ctl.seek_x, y, ctl.seek_w, height);
        c.color(col, 1.);
        c.pill(ctl.seek_x, y, ctl.seek_w * f, height);
        if t.seekable() {
            c.pill(ctl.seek_x + f * ctl.seek_w - 4., ctl.seek_y - 4., 8., 8.);
        }
    }
    pub(super) fn quiet(&self, c: &Canvas, t: &Track) {
        let x = CX - 110.;
        self.art_tile(c, t, x + 15., 6., 28.);
        c.color(WHITE, 0.98);
        c.text(self.title(t), x + 53., 19., 115., 13.5, true);
        c.color(JADE, 1.);
        c.waveform(
            x + 179.,
            20.,
            if self.motion_enabled() { self.time } else { 0. },
            t.playing,
        );
        if t.length > 0. {
            c.color(WHITE, 0.10);
            c.pill(x + 54., 33., 110., 1.6);
            c.color(self.accent(JADE), 0.95);
            c.pill(x + 54., 33., 110. * self.fraction(t), 1.6);
        }
    }
    pub(super) fn panorama_backdrop(&self, c: &Canvas) {
        let bounds = self.shape.layout.player_bounds();
        let (x, y, w, h) = bounds;
        if let Some(art) = self.cover {
            // Preserve the cover's aspect ratio. The edge and lower scrims keep
            // the title and controls legible on light as well as dark artwork.
            c.cover(art, bounds, 0., 0.53);
        } else {
            let sx = w / 438.;
            let sy = h / 212.;
            c.glow(
                x + 352. * sx,
                y + 51. * sy,
                228. * sy,
                (0.45, 0.29, 0.85),
                0.75,
            );
            c.glow(
                x + 233. * sx,
                y + 205. * sy,
                240. * sy,
                (0.11, 0.65, 0.78),
                0.50,
            );
            c.color(WHITE, 0.16);
            c.centered("♪", x + 321. * sx, y + 90. * sy, 148. * sx, 85. * sy, true);
        }
        self.dissolve_cover(c, |old| c.cover(old, bounds, 0., 0.53));
        c.gradient(
            (x, y),
            (x + w, y),
            &[
                (0., NIGHT, 0.88),
                (0.37, NIGHT, 0.70),
                (0.55, NIGHT, 0.56),
                (0.71, NIGHT, 0.08),
                (1., NIGHT, 0.04),
            ],
        );
        c.fill_box(x, y, w, h, 0.);
        c.gradient(
            (x, y),
            (x, y + h),
            &[
                (0., NIGHT, 0.46),
                (0.19, NIGHT, 0.),
                (0.53, NIGHT, 0.08),
                (1., NIGHT, 0.91),
            ],
        );
        c.fill_box(x, y, w, h, 0.);
        if self.motion_enabled()
            && self.tools.hub.style.cover_at > 0.
            && self.tools.hub.style.previous_cover.is_none()
        {
            let elapsed = (self.time - self.tools.hub.style.cover_at) * self.tools.hub.style.speed;
            c.color(NIGHT, 0.70 * (1. - elapsed / 0.27).clamp(0., 1.));
            c.fill_box(x, y, w, h, 0.);
        }
    }
    pub(super) fn panorama(&self, c: &Canvas, t: &Track) {
        let (x, y, w, _) = self.shape.layout.player_bounds();
        let ctl = PlayerControls::new(self.shape.layout).unwrap();
        let narrow = w < 350.;
        let inset = if narrow { 20. } else { 28. };
        let wave_x = x + w - if narrow { 53. } else { 60. };
        c.color(CREAM, 0.88);
        c.text(
            tr(if t.playing {
                "正在播放"
            } else {
                "已暂停"
            }),
            x + inset,
            y + if narrow { 22. } else { 25. },
            198_f64.min(w - 125.),
            12.,
            true,
        );
        c.color(CREAM, 1.);
        self.song_line(
            c,
            self.title(t),
            (
                x + inset - 3.,
                y + if narrow { 50. } else { 62. },
                216_f64.min(w * 0.60),
            ),
            if narrow { 24. } else { 30. },
            true,
        );
        c.color(WHITE, 0.94);
        c.text(
            self.subtitle(t),
            x + inset,
            y + if narrow { 76. } else { 97. },
            215_f64.min(w * 0.60),
            if narrow { 12.5 } else { 14.5 },
            false,
        );
        c.color(NIGHT, 0.56);
        c.pill(wave_x, y + if narrow { 10. } else { 12. }, 41., 28.);
        c.color(CREAM, 1.);
        c.waveform(
            wave_x + 9.,
            y + if narrow { 24. } else { 26. },
            if self.motion_enabled() { self.time } else { 0. },
            t.playing,
        );
        self.player_buttons(c, t, ctl, (WHITE, self.accent(CREAM), NIGHT));
        self.timeline(c, t, ctl, self.accent((1., 0.82, 0.58)), WHITE);
        let (start, end) = self.times(t);
        c.color(WHITE, 1.);
        let pad = if narrow { 16. } else { 24. };
        let space = ctl.seek_x - x - pad - 4.;
        c.text(&start, x + pad, ctl.seek_y - 0.5, space, 12., true);
        c.label(
            &end,
            (x + w - pad - space, ctl.seek_y - 0.5, space),
            12.,
            true,
            2,
        );
    }
    pub(super) fn focus_accent(&self) -> Rgb {
        let base = if self.tools.hub.focus.on_break {
            (0.73, 0.61, 1.)
        } else {
            JADE
        };
        self.accent(base)
    }
    pub(super) fn quiet_focus(&self, c: &Canvas) {
        let f = &self.tools.hub.focus;
        let accent = self.focus_accent();
        c.color(accent, 1.);
        c.text(
            tr(if f.on_break {
                "休息"
            } else if !f.started {
                "专注计时"
            } else if !f.running {
                "已暂停"
            } else {
                "专注中"
            }),
            87.,
            63.,
            135.,
            13.,
            true,
        );
        c.color(DIM, 1.);
        c.label(
            &format!("{}  {} min", tr("今日专注"), f.total / 60),
            (217., 63., 208.),
            12.,
            false,
            2,
        );
        c.color(WHITE, 1.);
        c.text(&clock(f.seconds), 83., 108., 268., 57., false);
        let fraction = 1. - (f.seconds as f64 / f.duration().max(1) as f64).min(1.);
        for j in 0..=76 {
            let x = 88. + j as f64 * 4.4;
            let h = if j % 4 == 0 { 18. } else { 10. };
            c.color(
                if j as f64 <= 76. * fraction {
                    accent
                } else {
                    DIM
                },
                if j as f64 <= 76. * fraction { 1. } else { 0.37 },
            );
            c.pill(x, 161. - h, 1.7, h);
        }
        c.color(accent, 1.);
        c.pill(88. + 334.4 * fraction, 135., 2., 28.);
    }
}
