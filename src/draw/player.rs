//! Adaptive music and focus views. All labels use Pango, including the moving title.
use super::*;
use crate::hub::clock;
use crate::tools::Action;

pub(super) const JADE: Rgb = (0.44, 0.94, 0.81);
pub(super) const CREAM: Rgb = (1., 0.94, 0.83);
const NIGHT: Rgb = (0.016, 0.023, 0.05);

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    (
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
    )
}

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
    pub(super) fn album_transition(&self) -> f64 {
        let s = &self.tools.hub.style;
        if !self.motion_enabled() || s.previous_cover.is_none() {
            return 1.;
        }
        let t = ((self.time - s.cover_at) * s.speed / 0.27).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }

    pub(super) fn album_palette(&self) -> (Rgb, Rgb) {
        let colors =
            |a: Option<&Art>| a.map_or((AMBER, (0.03, 0.48, 0.56)), |a| (a.color, a.secondary));
        let current = colors(self.cover);
        let previous = colors(self.tools.hub.style.previous_cover.as_ref());
        let progress = self.album_transition();
        (
            mix(previous.0, current.0, progress),
            mix(previous.1, current.1, progress),
        )
    }

    pub(super) fn transport_modes(&self, c: &Canvas, t: &Track) {
        let Some((shuffle, repeat, y)) = self.shape.transport_options() else {
            return;
        };
        let accent = self.accent(JADE);
        for (x, action, on, enabled) in [
            (
                shuffle,
                Action::Shuffle,
                t.shuffle == Some(true),
                t.supports(0),
            ),
            (
                repeat,
                Action::Repeat,
                matches!(t.repeat.as_str(), "Track" | "Playlist"),
                t.supports(1),
            ),
        ] {
            if !enabled {
                continue;
            }
            let hot = self.hot == Some(Hit::Tool(action));
            if hot || on {
                c.color(
                    if on { accent } else { WHITE },
                    if hot { 0.26 } else { 0.14 },
                );
                c.pill(x - 15., y - 15., 30., 30.);
            }
            c.color(
                if on { accent } else { WHITE },
                if hot || on { 1. } else { 0.82 },
            );
            unsafe {
                cairo_save(c.0);
                cairo_translate(c.0, x, y);
                cairo_set_line_width(c.0, 1.65);
                cairo_set_line_cap(c.0, 1);
            }
            for sign in [1., -1.] {
                if action == Action::Shuffle {
                    c.stroke(&[
                        (-8., 5. * sign),
                        (-5., 5. * sign),
                        (4., -5. * sign),
                        (8., -5. * sign),
                    ]);
                    c.stroke(&[(5.5, -7.5 * sign), (8., -5. * sign), (5.5, -2.5 * sign)]);
                } else {
                    c.stroke(&[
                        (-8. * sign, 1. * sign),
                        (-8. * sign, -3. * sign),
                        (-6. * sign, -5. * sign),
                        (6. * sign, -5. * sign),
                    ]);
                    c.stroke(&[
                        (3.5 * sign, -7.5 * sign),
                        (6. * sign, -5. * sign),
                        (3.5 * sign, -2.5 * sign),
                    ]);
                }
            }
            if action == Action::Repeat && t.repeat == "Track" {
                c.centered("1", 0., 0., 8., 8., true);
            }
            unsafe {
                cairo_restore(c.0);
            }
        }
    }
    pub(super) fn volume_bar(&self, c: &Canvas, bar: VolumeBar, t: &Track, panel: bool) {
        let Some(level) = self.volume_drag.or(t.volume) else {
            return;
        };
        let (x, y, w) = (bar.x, bar.y, bar.width);
        let hot = self.volume_drag.is_some() || matches!(self.hot, Some(Hit::Volume(_)));
        let accent = if self.mist() {
            material::PURPLE
        } else {
            self.accent(JADE)
        };
        let speaker = x - 19.;
        if !panel {
            if self.mist() {
                Canvas(c.0, false).color(WHITE, if hot { 0.83 } else { 0.44 });
            } else {
                c.color(NIGHT, if hot { 0.72 } else { 0.51 });
            }
            c.pill(x - 36., y - 14., w + 47., 28.);
        }
        c.color(WHITE, 0.9);
        c.polygon(&[
            (speaker - 7., y - 2.),
            (speaker - 4., y - 2.),
            (speaker, y - 5.5),
            (speaker, y + 5.5),
            (speaker - 4., y + 2.),
            (speaker - 7., y + 2.),
        ]);
        unsafe {
            cairo_save(c.0);
            cairo_set_line_width(c.0, 1.4);
            cairo_set_line_cap(c.0, 1);
            if level > 0. {
                for radius in [4., 7.] {
                    if radius < 5. || level > 0.5 {
                        cairo_new_path(c.0);
                        cairo_arc(c.0, speaker, y, radius, -0.72, 0.72);
                        cairo_stroke(c.0);
                    }
                }
            } else {
                c.stroke(&[(speaker + 2., y - 2.), (speaker + 6., y + 2.)]);
                c.stroke(&[(speaker + 2., y + 2.), (speaker + 6., y - 2.)]);
            }
            cairo_restore(c.0);
        }
        let width = w * level.clamp(0., 1.);
        c.color(if self.mist() { material::SLATE } else { WHITE }, 0.23);
        c.pill(x, y - 2., w, 4.);
        c.color(accent, 1.);
        if width > 0. {
            c.pill(x, y - 2., width, 4.);
        }
        if hot {
            c.color(WHITE, 1.);
            c.pill(x + width - 4.5, y - 4.5, 9., 9.);
        }
        let percent = format!("{:.0}%", level * 100.);
        if panel {
            c.color(WHITE, 0.92);
            c.label(&percent, (x + w + 5., y, 41.), 11., true, 2);
        } else if hot {
            c.color(NIGHT, 0.85);
            c.pill(x + w / 2. - 25., y - 39., 50., 21.);
            Canvas(c.0, false).color(WHITE, 1.);
            c.centered(&percent, x + w / 2., y - 28., 47., 11., true);
        }
    }
    pub(super) fn seek_hint(&self, c: &Canvas, t: &Track, x: f64, y: f64, w: f64) {
        let Some(f) = self.drag.or(match self.hot {
            Some(Hit::Seek(f)) => Some(f),
            _ => None,
        }) else {
            return;
        };
        if !t.seekable() {
            return;
        }
        let px = x + w * f;
        let label = timestamp(t.length * f);
        let half = if label.len() > 5 { 32. } else { 23. };
        let center = px.clamp(x + half - 7., x + w - half + 7.);
        c.color(NIGHT, 0.95);
        c.pill(center - half, y - 25., half * 2., 18.);
        c.color(WHITE, 1.);
        c.centered(&label, center, y - 16., half * 2. - 2., 10.5, true);
        c.pill(px - 2., y - 3., 4., 6.);
    }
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
            let f = self.album_transition();
            if f < 1. {
                unsafe {
                    cairo_push_group(c.0);
                }
                draw(previous);
                unsafe {
                    cairo_pop_group_to_source(c.0);
                    cairo_paint_with_alpha(c.0, 1. - f);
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
    pub(super) fn subtitle(
        &self,
        c: &Canvas,
        t: &Track,
        (x, y, width): (f64, f64, f64),
        size: f64,
        ink: Rgb,
    ) {
        let h = size * 1.65;
        if !self.lyric_line(
            c,
            t,
            (x, y - h / 2., width, h),
            size,
            (ink, self.accent(JADE)),
            0,
        ) {
            c.color(ink, 1.);
            c.text(
                if t.artist.is_empty() {
                    tr("未知艺术家")
                } else {
                    &t.artist
                },
                x,
                y,
                width,
                size,
                false,
            );
        }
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
        self.seek_hint(c, t, ctl.seek_x, ctl.seek_y, ctl.seek_w);
    }
    // Use the same spring as the outline. A quick reversal of the pointer
    // retraces the transition, including when the track is paused.
    pub(super) fn adaptive_music(&self, c: &Canvas, t: &Track) {
        let k = if self.motion_enabled() {
            self.shape.detail.clamp(0., 1.)
        } else {
            f64::from(self.mode == Mode::Expanded)
        };
        if k < 0.001 {
            self.quiet(c, t);
            return;
        }
        // The target layout switches immediately, before the spring catches up.
        // Draw the outgoing expanded content in its own control coordinates.
        let expanded = Self {
            shape: Shape {
                layout: Layout::Panorama,
                ..self.shape
            },
            ..*self
        };
        if k >= 0.999 {
            expanded.panorama(c, t);
            return;
        }
        let f = ((k - 0.15) / 0.70).clamp(0., 1.);
        let fade = f * f * (3. - 2. * f);
        unsafe {
            if fade > 0. {
                cairo_save(c.0);
                cairo_push_group(c.0);
                let scale = 0.86 + 0.14 * k;
                cairo_translate(c.0, CX * (1. - scale), -7. * (1. - k));
                cairo_scale(c.0, scale, scale);
                expanded.panorama(c, t);
                cairo_pop_group_to_source(c.0);
                cairo_paint_with_alpha(c.0, fade);
                cairo_restore(c.0);
            }
            if fade < 1. && self.pulse.is_none() {
                cairo_save(c.0);
                cairo_push_group(c.0);
                cairo_translate(c.0, 0., 8. * k);
                self.quiet(c, t);
                cairo_pop_group_to_source(c.0);
                cairo_paint_with_alpha(c.0, 1. - fade);
                cairo_restore(c.0);
            }
        }
    }

    fn quiet(&self, c: &Canvas, t: &Track) {
        if self.tools.hub.compact_timer() {
            let x = CX - 138.;
            let raw = Canvas(c.0, false);
            let accent = if self.mist() { material::PURPLE } else { JADE };
            self.art_tile(&raw, t, x + 11., 8., 30.);
            raw.color(if self.mist() { material::INK } else { WHITE }, 1.);
            self.song_line(&raw, self.title(t), (x + 49., 22., 81.), 13.5, false);
            raw.color(accent, 1.);
            raw.waveform(
                x + 135.,
                23.,
                if self.motion_enabled() { self.time } else { 0. },
                t.playing,
            );
            raw.color(WHITE, if self.mist() { 0.72 } else { 0.086 });
            raw.pill(x + 169., 8., 98., 30.);
            raw.color(accent, 1.);
            raw.symbol(Panel::Focus, x + 187., 23.);
            raw.centered(
                &clock(self.tools.hub.focus.seconds),
                x + 229.,
                23.,
                62.,
                14.,
                true,
            );
            return;
        }
        let x = CX - 110.;
        let accent = if self.mist() {
            material::PURPLE
        } else {
            self.accent(JADE)
        };
        let (a, b) = self.album_palette();
        if self.mist() {
            let raw = Canvas(c.0, false);
            raw.color(WHITE, 0.51);
            raw.pill(x + 166., 6., 43., 28.);
        }
        c.glow(x + 28., 20., 88., a, self.glow * 0.44);
        c.glow(x + 200., 28., 74., b, self.glow * 0.30);
        self.art_tile(c, t, x + 13., 6., 28.);
        c.color(WHITE, 0.98);
        self.song_line(c, self.title(t), (x + 50., 13., 116.), 12.5, false);
        c.color(DIM, 0.9);
        c.text(
            if t.paused { tr("已暂停") } else { &t.artist },
            x + 50.,
            26.,
            110.,
            10.,
            false,
        );
        c.color(accent, 1.);
        c.waveform(
            x + 179.,
            20.,
            if self.motion_enabled() { self.time } else { 0. },
            t.playing,
        );
        if t.length > 0. {
            c.color(WHITE, 0.10);
            c.pill(x + 50., 34., 112., 1.8);
            c.color(accent, 0.95);
            c.pill(x + 50., 34., 112. * self.fraction(t), 1.8);
        }
    }
    pub(super) fn panorama_backdrop(&self, c: &Canvas) {
        let bounds = if matches!(self.shape.layout, Layout::Pair(_)) {
            self.shape.layout.player_bounds()
        } else {
            Layout::Panorama.player_bounds()
        };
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
        let (warm, cool) = self.album_palette();
        let drift = if self.motion_enabled() && self.track.is_some_and(|t| t.playing) {
            (self.time * 0.28 * self.tools.hub.style.speed).sin()
        } else {
            0.
        };
        c.glow(
            x + w * (0.72 + 0.09 * drift),
            y + h * 0.24,
            w * 0.48,
            warm,
            0.23 * self.glow,
        );
        c.glow(
            x + w * (0.24 - 0.06 * drift),
            y + h * 0.77,
            w * 0.54,
            cool,
            0.36 * self.glow,
        );
        let hub = &self.tools.hub;
        // Keep contrast across the full line, without drawing a band across the artwork.
        let lyrics = hub.lyrics_on && !hub.sharing && !hub.lyrics.is_empty();
        c.gradient(
            (x, y),
            (x + w, y),
            &[
                (0., NIGHT, 0.88),
                (0.37, NIGHT, 0.70),
                (0.55, NIGHT, if lyrics { 0.66 } else { 0.56 }),
                (0.71, NIGHT, if lyrics { 0.54 } else { 0.08 }),
                (1., NIGHT, if lyrics { 0.18 } else { 0.04 }),
            ],
        );
        c.fill_box(x, y, w, h, 0.);
        c.gradient(
            (x, y),
            (x, y + h),
            &[
                (0., NIGHT, 0.79),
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
        self.player_navigation(c);
        if self.shape.layout == Layout::Panorama {
            self.album_player(c, t, ctl);
            return;
        }
        let inset = 20.;
        self.source_name(c, t, CREAM);
        c.color(CREAM, 1.);
        self.song_line(
            c,
            self.title(t),
            (
                x + inset,
                y + 56.,
                if self.tools.hub.source_count > 1 {
                    172.
                } else {
                    w - 2. * inset
                },
            ),
            22.,
            false,
        );
        self.subtitle(
            c,
            t,
            (x + inset, y + 80., w - 2. * inset),
            12.8,
            (0.88, 0.87, 0.91),
        );
        self.player_buttons(c, t, ctl, (WHITE, self.accent(CREAM), NIGHT));
        self.transport_modes(c, t);
        if let Some(bar) = VolumeBar::player(self.shape.layout) {
            self.volume_bar(c, bar, t, false);
        }
        self.timeline(c, t, ctl, self.accent((1., 0.82, 0.58)), WHITE);
        let (start, end) = self.times(t);
        c.color(WHITE, 1.);
        let pad = 16.;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adaptive_player_can_reverse_at_both_ends_of_the_spring() {
        let mut tools = Tools::default();
        tools.hub.style.accent = crate::hub::Accent::Art;
        let track = Track::demo();
        let cover = Art::demo();
        let mut view = View {
            mode: Mode::Compact,
            tools: &tools,
            shape: Shape::presented(Mode::Compact, Layout::Standard),
            pulse: None,
            opacity: 1.,
            track: Some(&track),
            cover: cover.as_ref(),
            notice: None,
            chat_badge: None,
            indicator: None,
            icon: None,
            time: 2.,
            animate: true,
            drag: None,
            volume_drag: None,
            glow: 0.6,
            hot: None,
        };
        unsafe {
            let bitmap = cairo_image_surface_create(0, 512, 240);
            let cr = cairo_create(bitmap);
            for mode in [Mode::Compact, Mode::Expanded] {
                for k in [1., 0.9999, 0.91, 0.55, 0.15, 0.] {
                    view.mode = mode;
                    view.shape = Shape::presented(mode, tools.hub.layout(mode, true));
                    view.shape.w = 220. + 218. * k;
                    view.shape.h = 40. + 172. * k;
                    view.shape.detail = k;
                    view.draw(cr);
                }
            }
            cairo_destroy(cr);
            cairo_surface_destroy(bitmap);
        }
    }
}
