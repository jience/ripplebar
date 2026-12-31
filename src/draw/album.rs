//! Shared player header, album turntable and scrub waveform.
use super::*;
use crate::tools::Action;

const NIGHT: Rgb = (0.033, 0.035, 0.060);

impl View<'_> {
    pub(super) fn player_navigation(&self, c: &Canvas) {
        let Some((x, y, scale)) = self.shape.player_header() else {
            return;
        };
        unsafe {
            cairo_save(c.0);
            cairo_translate(c.0, x, y);
            cairo_scale(c.0, scale, scale);
            self.navigation(c, Panel::Music);
            cairo_restore(c.0);
        }
    }

    // The player list is still accessible through the Music tab and cover.
    pub(super) fn source_name(&self, c: &Canvas, t: &Track, accent: Rgb) {
        let h = &self.tools.hub;
        if h.source_count > 1 && !h.source_name.is_empty() {
            let Some((x, y, w)) = self.shape.source_switch() else {
                return;
            };
            let hot = self.hot == Some(Hit::Tool(Action::Source(1)));
            c.color(accent, if hot { 0.24 } else { 0.12 });
            c.pill(x - 5., y - 11., w + 10., 22.);
            c.color(accent, 1.);
            c.centered(
                &format!("⇄ {}", h.source_name),
                x + w / 2.,
                y,
                w,
                10.5,
                true,
            );
        } else if self.shape.layout == Layout::Panorama {
            c.color(accent, 0.95);
            c.waveform(
                CX + 165.,
                66.,
                if self.motion_enabled() { self.time } else { 0. },
                t.playing,
            );
        }
    }

    fn sleeve(&self, c: &Canvas, t: &Track, x: f64) {
        let size = if self.mist() { 108. } else { 118. };
        if self.mist() {
            let cx = x + 105.;
            let cy = 111.;
            c.color(NIGHT, 0.16);
            c.pill(cx - 65., cy - 62., 130., 130.);
            c.gradient(
                (cx - 55., cy - 60.),
                (cx + 58., cy + 65.),
                &[
                    (0., (0.30, 0.21, 0.25), 1.),
                    (0.37, NIGHT, 1.),
                    (0.66, (0.28, 0.20, 0.26), 1.),
                    (1., NIGHT, 1.),
                ],
            );
            c.pill(cx - 64., cy - 64., 128., 128.);
            c.color(WHITE, 0.17);
            for i in 0..22 {
                c.ring(cx, cy, 29. + i as f64 * 1.5, 1., 0.45);
            }
            c.color(self.accent(AMBER), 1.);
            c.pill(cx - 24., cy - 24., 48., 48.);
        }
        let cx = x + if self.mist() { 84. } else { 95. };
        let cy = 111.;
        unsafe {
            cairo_save(c.0);
            cairo_translate(c.0, cx, cy);
            if self.mist() {
                cairo_rotate(c.0, -0.065);
            }
            c.color(NIGHT, 0.13);
            c.fill_box(-size / 2. - 1., -size / 2. + 3., size + 2., size + 2., 14.);
            let radius = if self.mist() { 10. } else { 17. };
            let frame = (-size / 2., -size / 2., size, size);
            if let Some(art) = self.cover {
                c.cover(art, frame, radius, if t.art == "demo" { 0.81 } else { 0.5 });
            } else {
                c.picture(None, -size / 2., -size / 2., size, Picture::Music);
            }
            self.dissolve_cover(c, |previous| c.cover(previous, frame, radius, 0.5));
            if self.hot == Some(Hit::Tool(Action::Select(Panel::Music)))
                && self
                    .tools
                    .hub
                    .style
                    .light_point
                    .is_some_and(|(px, py)| px < x + 175. && py >= 47.)
            {
                c.color(NIGHT, 0.42);
                c.fill_box(-size / 2., -size / 2., size, size, radius);
                c.color(WHITE, 1.);
                c.centered(tr("音乐来源"), 0., 0., 113., 12., true);
            }
            cairo_restore(c.0);
        }
    }

    fn waveform_seek(&self, c: &Canvas, t: &Track, ctl: PlayerControls, accent: Rgb) {
        let f = self.fraction(t);
        let selected = self.drag.is_some() || matches!(self.hot, Some(Hit::Seek(_)));
        let mut bars = [0.; 49];
        // A decorative progress track, independent of optional audio capture.
        for (i, value) in bars.iter_mut().enumerate() {
            let u = i as f64 / 48.;
            let level = (0.43
                + 0.28 * (34. * u).cos()
                + 0.24 * (72. * u).sin()
                + 0.15 * (i as f64 * 1.71).cos())
            .clamp(0., 1.);
            *value =
                3. + (if selected { 19. } else { 15. }) * level * (0.39 + 0.61 * (PI * u).sin());
        }
        for (i, h) in bars.iter().enumerate() {
            let u = i as f64 / 48.;
            if u <= f && t.length > 0. {
                c.color(accent, 1.);
            } else {
                c.color(WHITE, 0.32);
            }
            c.pill(
                ctl.seek_x + u * ctl.seek_w - 1.3,
                ctl.seek_y - h / 2.,
                2.6,
                *h,
            );
        }
        self.seek_hint(c, t, ctl.seek_x, ctl.seek_y, ctl.seek_w);
    }

    pub(super) fn album_player(&self, c: &Canvas, t: &Track, ctl: PlayerControls) {
        let (x, _, w, h) = self.shape.layout.player_bounds();
        let mist = self.mist();
        let raw = &Canvas(c.0, false);
        let accent = if mist {
            material::PURPLE
        } else {
            self.accent((1., 0.76, 0.62))
        };
        let ink = if mist { material::INK } else { WHITE };
        let dim = if mist { material::SLATE } else { DIM };
        let (warm, cool) = self.album_palette();
        let drift = if t.playing && self.motion_enabled() {
            (self.time * 0.28).sin()
        } else {
            0.
        };
        raw.glow(
            x + 82. + 14. * drift,
            119.,
            190.,
            warm,
            self.glow * if mist { 0.35 } else { 0.52 },
        );
        raw.glow(x + w - 48., 56., 159., cool, self.glow * 0.21);
        if mist {
            raw.color(WHITE, 0.61);
            raw.fill_box(x + 14., 44., w - 28., h - 51., 20.);
        }
        self.sleeve(raw, t, x);
        let multi = self.tools.hub.source_count > 1 && !self.tools.hub.source_name.is_empty();
        raw.color(ink, 1.);
        self.song_line(
            raw,
            self.title(t),
            (ctl.seek_x, 66., if multi { 142. } else { 178. }),
            20.,
            false,
        );
        self.source_name(raw, t, accent);
        self.subtitle(c, t, (ctl.seek_x, 94., ctl.seek_w), 13.5, DIM);
        if mist {
            self.timeline(raw, t, ctl, accent, ink);
        } else {
            self.waveform_seek(raw, t, ctl, accent);
        }
        let (start, end) = self.times(t);
        raw.color(dim, 1.);
        raw.text(&start, ctl.seek_x, 142., 80., 10.8, false);
        raw.label(
            &end,
            (ctl.seek_x + ctl.seek_w - 80., 142., 80.),
            10.8,
            false,
            2,
        );
        self.player_buttons(raw, t, ctl, (ink, accent, if mist { WHITE } else { NIGHT }));
        self.transport_modes(c, t);
        if let Some(bar) = VolumeBar::player(self.shape.layout) {
            self.volume_bar(c, bar, t, false);
        }
    }
}
