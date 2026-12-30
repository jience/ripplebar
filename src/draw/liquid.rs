//! Layered glass tint and edge highlights over Shell's non-interactive backdrop.
use super::*;
use crate::tools::Action;

impl View<'_> {
    // The Shell blur is rectangular. Blend the material into its own tint
    // before that rectangle ends, so the raw desktop cannot outline it.
    pub(super) fn glass_edges(&self, c: &Canvas, base: Rgb, density: f64) {
        let s = self.shape;
        // Cover rounding at fractional scales. A wide fade and a neutral reflection
        // avoid replacing the seam with a dark strip on lighter backgrounds.
        let pad = s.glass_inset() + 3.;
        let alpha = s.opacity * self.opacity;
        let tint = |v: f64| v * density + 0.32 * (1. - density);
        let rim = (tint(base.0), tint(base.1), tint(base.2));
        let x = (pad / s.w).min(0.45);
        let end = (x + 0.22).min(0.5);
        c.gradient(
            (CX - s.w / 2., 0.),
            (CX + s.w / 2., 0.),
            &[
                (x, rim, alpha),
                (end, rim, 0.),
                (1. - end, rim, 0.),
                (1. - x, rim, alpha),
            ],
        );
        unsafe { cairo_paint_with_alpha(c.0, 1.) };
        c.gradient(
            (0., s.h * 0.64 - pad),
            (0., s.h - pad),
            &[(0., rim, 0.), (1., rim, alpha)],
        );
        unsafe { cairo_paint_with_alpha(c.0, 1.) };
    }

    pub(super) fn liquid_material(&self, c: &Canvas) {
        let s = self.shape;
        let style = &self.tools.hub.style;
        let (x, y) = style
            .light_point
            .filter(|_| self.motion_enabled())
            .unwrap_or((CX - s.w * 0.25, s.h * 0.26));
        let opacity = self.opacity * s.opacity.clamp(0., 1.);
        let strength = match style.liquid_tone.as_str() {
            "airy" => 0.23,
            "ink" => 0.038,
            _ => 0.12,
        } * opacity;
        c.gradient(
            (CX, 0.),
            (CX, s.h),
            &[
                (0., (0., 0., 0.), 0.88 * opacity),
                (0.32, WHITE, 0.02 * opacity),
                (0.8, (0.39, 0.35, 0.62), 0.07 * opacity),
                (1., (0.07, 0.06, 0.15), 0.30 * opacity),
            ],
        );
        unsafe { cairo_paint_with_alpha(c.0, 1.) };
        let tint = self.accent((0.53, 0.64, 1.));
        c.glow(x, y, s.w * 0.49, WHITE, strength);
        c.glow(CX + (CX - x) * 0.6, s.h, s.w * 0.55, tint, strength * 1.15);
        c.glow(x, s.h + 7., 64., WHITE, strength * 1.4);
        // Keep the reflections local so neither side forms a full-height rail.
        let spread = (s.h * 0.7).min(92.);
        c.glow(CX - s.w * 0.48, 0., spread, WHITE, strength);
        c.glow(CX + s.w * 0.46, s.h * 0.8, spread, tint, strength);
    }

    pub(super) fn pin_button(&self, c: &Canvas, x: f64, y: f64) {
        let style = &self.tools.hub.style;
        let hit = Hit::Tool(Action::Hold);
        let hot = self.hot == Some(hit);
        let col = if style.pinned {
            self.accent(super::player::JADE)
        } else {
            WHITE
        };
        c.color(col, if hot || style.pinned { 0.21 } else { 0.085 });
        c.pill(x - 13., y - 13., 26., 26.);
        unsafe {
            cairo_save(c.0);
            cairo_translate(c.0, x, y);
            if !style.pinned {
                cairo_rotate(c.0, 0.53);
            }
            cairo_set_line_cap(c.0, 1);
            cairo_set_line_width(c.0, 1.5);
            c.color(col, if hot || style.pinned { 1. } else { 0.86 });
            if style.pinned {
                c.polygon(&[
                    (-3., -6.),
                    (3., -6.),
                    (3., -1.),
                    (6., 2.),
                    (-6., 2.),
                    (-3., -1.),
                ]);
            } else {
                c.stroke(&[
                    (-3., -6.),
                    (-3., -1.),
                    (-6., 2.),
                    (6., 2.),
                    (3., -1.),
                    (3., -6.),
                ]);
            }
            c.stroke(&[(-4., -6.), (4., -6.)]);
            c.stroke(&[(0., 2.), (0., 7.)]);
            cairo_restore(c.0);
        }
    }

    pub(super) fn studio(&self, c: &Canvas, t: &Track) {
        let visual = self.shape.layout.has_spectrum();
        let ctl = PlayerControls::new(self.shape.layout).unwrap();
        let top_edge = self.shape.layout.player_bounds().1;
        let accent = self.accent(super::player::JADE);
        let art_x = ctl.center - 174.;
        unsafe {
            cairo_save(c.0);
            cairo_translate(c.0, 0., top_edge);
        }
        let (side, top) = if visual { (46., 13.) } else { (72., 17.) };
        self.art_tile(c, t, art_x, top, side);
        let tx = art_x + side + 15.;
        let width = ctl.center + 131. - tx;
        if !visual {
            c.color(accent, 1.);
            c.waveform(
                tx,
                27.,
                if self.motion_enabled() { self.time } else { 0. },
                t.playing,
            );
            c.text(
                tr(if t.playing {
                    "正在播放"
                } else {
                    "已暂停"
                }),
                tx + 27.,
                27.,
                width - 27.,
                11.,
                true,
            );
        }
        c.color(WHITE, 1.);
        self.song_line(
            c,
            self.title(t),
            (tx, if visual { 24. } else { 51. }, width),
            if visual { 17. } else { 20. },
            false,
        );
        c.color(WHITE, 0.8);
        c.text(
            self.subtitle(t),
            tx,
            if visual { 47. } else { 74. },
            width,
            13.,
            false,
        );
        if visual {
            let has_data = self.tools.hub.style.spectrum.is_some();
            let status = if !t.playing {
                "暂停采集"
            } else if t.art == "demo" {
                "示例频谱"
            } else if has_data {
                "正在监听系统输出"
            } else {
                "等待系统音频"
            };
            c.color((0.015, 0.022, 0.06), 0.46);
            c.fill_box(ctl.center - 177., 66., 354., 78., 14.);
            if has_data {
                self.spectrum(c, (ctl.center - 166., 71., 332., 68.));
                c.color(accent, 0.8);
                c.text(tr(status), ctl.center - 165., 79., 140., 9., false);
            } else {
                c.color(DIM, 1.);
                c.centered(tr(status), ctl.center, 105., 300., 12., false);
            }
        }
        unsafe {
            cairo_restore(c.0);
        }
        self.timeline(c, t, ctl, accent, WHITE);
        let (a, b) = self.times(t);
        c.color(WHITE, 0.9);
        c.text(&a, ctl.center - 175., ctl.seek_y, 43., 11., true);
        c.label(&b, (ctl.center + 132., ctl.seek_y, 43.), 11., true, 2);
        self.player_buttons(c, t, ctl, (WHITE, WHITE, (0.09, 0.08, 0.16)));
        for (x, act, icon, enabled, on) in [
            (
                ctl.center - 151.,
                Action::Shuffle,
                "⇄",
                t.shuffle.is_some(),
                t.shuffle == Some(true),
            ),
            (
                ctl.center + 151.,
                Action::Repeat,
                if t.repeat == "Track" { "↻¹" } else { "↻" },
                !t.repeat.is_empty(),
                matches!(t.repeat.as_str(), "Track" | "Playlist"),
            ),
        ] {
            let hot = self.hot == Some(Hit::Tool(act));
            if hot || on {
                c.color(accent, 0.14);
                c.pill(x - 16., ctl.y - 16., 32., 32.);
            }
            c.color(
                if on { accent } else { WHITE },
                if enabled { 0.9 } else { 0.24 },
            );
            c.centered(icon, x, ctl.y, 32., 19., true);
        }
    }
}
