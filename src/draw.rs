use crate::art::{AMBER, Art, BLUE, Rgb};
use crate::chat::Client;
use crate::i18n::tr;
use crate::model::*;
use crate::tools::{Panel, Tools};
mod album;
mod arrange;
mod dashboard;
mod duet;
mod effects;
mod fusion;
mod inbox;
mod launcher;
mod liquid;
mod lyrics;
mod material;
mod notifications;
mod panels;
mod player;
pub mod preview;
mod spectrum;
#[cfg(test)]
mod tests;
mod usage;
mod vinyl;
mod weather;
mod workspace;
use crate::native::*;
use std::f64::consts::{FRAC_PI_2, PI};
use std::path::Path;

const WHITE: Rgb = (1., 1., 1.);
const DIM: Rgb = (0.76, 0.75, 0.77);

pub struct View<'a> {
    pub pulse: Option<Pulse>,
    pub mode: Mode,
    pub tools: &'a Tools,
    pub opacity: f64,
    pub shape: Shape,
    pub track: Option<&'a Track>,
    pub cover: Option<&'a Art>,
    pub notice: Option<&'a Notice>,
    pub chat_badge: Option<Client>,
    pub indicator: Option<&'a Indicator>,
    pub icon: Option<&'a Art>,
    pub time: f64,
    pub animate: bool,
    pub drag: Option<f64>,
    pub volume_drag: Option<f64>,
    pub glow: f64,
    pub hot: Option<Hit>,
}

// The second field maps the common dark-surface drawing tokens to light ink.
// Artwork and surfaces with an explicit palette always use the raw canvas.
struct Canvas(Ptr, bool);

impl Canvas {
    fn color(&self, c: Rgb, a: f64) {
        let (c, a) = if self.1 {
            material::light_ink(c, a)
        } else {
            (c, a)
        };
        unsafe { cairo_set_source_rgba(self.0, c.0, c.1, c.2, a.clamp(0., 1.)) }
    }
    fn round(&self, x: f64, y: f64, w: f64, h: f64, r: f64) {
        let r = r.min(w / 2.).min(h / 2.);
        unsafe {
            cairo_new_path(self.0);
            for (x, y, start) in [
                (x + w - r, y + r, -FRAC_PI_2),
                (x + w - r, y + h - r, 0.),
                (x + r, y + h - r, FRAC_PI_2),
                (x + r, y + r, PI),
            ] {
                cairo_arc(self.0, x, y, r, start, start + FRAC_PI_2);
            }
            cairo_close_path(self.0);
        }
    }
    fn fill(&self) {
        unsafe { cairo_fill(self.0) }
    }
    fn pill(&self, x: f64, y: f64, w: f64, h: f64) {
        if w <= 0. || h <= 0. {
            return;
        }
        self.round(x, y, w, h, h / 2.);
        self.fill();
    }
    fn polygon(&self, points: &[(f64, f64)]) {
        unsafe {
            cairo_new_path(self.0);
            for (x, y) in points {
                cairo_line_to(self.0, *x, *y);
            }
            cairo_close_path(self.0);
            self.fill();
        }
    }
    fn text(&self, value: &str, x: f64, y: f64, max: f64, size: f64, bold: bool) {
        self.label(value, (x, y, max), size, bold, 0);
    }
    fn centered(&self, value: &str, x: f64, y: f64, max: f64, size: f64, bold: bool) {
        self.label(value, (x - max / 2., y, max), size, bold, 1);
    }
    fn label(
        &self,
        value: &str,
        (x, y, max): (f64, f64, f64),
        size: f64,
        bold: bool,
        alignment: i32,
    ) {
        unsafe {
            let layout = pango_cairo_create_layout(self.0);
            let desc = pango_font_description_from_string(
                if bold { c"Sans Bold" } else { c"Sans" }.as_ptr(),
            );
            pango_font_description_set_absolute_size(desc, size * 1024.);
            pango_layout_set_font_description(layout, desc);
            pango_font_description_free(desc);
            pango_layout_set_width(layout, (max * 1024.) as i32);
            pango_layout_set_alignment(layout, alignment);
            pango_layout_set_ellipsize(layout, 3);
            pango_layout_set_single_paragraph_mode(layout, 1);
            pango_layout_set_text(layout, string(value).as_ptr(), -1);
            let mut height = 0;
            pango_layout_get_pixel_size(layout, std::ptr::null_mut(), &mut height);
            cairo_move_to(self.0, x, (y - height as f64 / 2.).round());
            pango_cairo_show_layout(self.0, layout);
            g_object_unref(layout);
        }
    }
    fn glow(&self, x: f64, y: f64, r: f64, c: Rgb, a: f64) {
        if a <= 0. {
            return;
        }
        unsafe {
            let p = cairo_pattern_create_radial(x, y, 0., x, y, r);
            for (s, m) in [(0., 1.), (0.24, 0.8), (0.52, 0.34), (0.8, 0.07), (1., 0.)] {
                cairo_pattern_add_color_stop_rgba(p, s, c.0, c.1, c.2, a * m);
            }
            cairo_set_source(self.0, p);
            // Pixels beyond the final, transparent stop contribute nothing.
            // Leave one logical pixel of padding so the edge cannot clip the gradient.
            cairo_new_path(self.0);
            cairo_rectangle(self.0, x - r - 1., y - r - 1., r * 2. + 2., r * 2. + 2.);
            cairo_fill(self.0);
            cairo_pattern_destroy(p);
        }
    }
    fn indicator(&self, event: &Indicator, glow: f64) {
        use IndicatorKind::*;
        let ice = (0.43, 0.82, 1.);
        let green = (0.40, 0.93, 0.64);
        let gold = (1., 0.73, 0.30);
        let (title, accent) = match event.kind {
            Volume if event.percent > 100 => ("音量增强", gold),
            Volume => ("音量", ice),
            Muted => ("已静音", (1., 0.48, 0.38)),
            Brightness => ("屏幕亮度", gold),
            Headphones => ("已切换至耳机", ice),
            Output => ("已切换音频输出", ice),
            Charging => ("正在充电", green),
            Charged => ("电量已满", green),
            Battery => ("使用电池供电", if event.percent <= 20 { gold } else { ice }),
        };
        let x = CX - 112.;
        let y = 29.;
        self.glow(x, y, 78., accent, glow * 0.62);
        self.color(accent, 1.);
        unsafe {
            cairo_save(self.0);
            cairo_translate(self.0, x, y);
            cairo_set_line_width(self.0, 2.3);
            cairo_set_line_cap(self.0, 1);
            match event.kind {
                Volume | Muted | Output => {
                    self.polygon(&[
                        (-12., -4.),
                        (-7., -4.),
                        (-1., -10.),
                        (-1., 10.),
                        (-7., 4.),
                        (-12., 4.),
                    ]);
                    if event.kind == Muted {
                        for dy in [-3.5, 3.5] {
                            cairo_move_to(self.0, 4., dy);
                            cairo_line_to(self.0, 11., -dy);
                        }
                        cairo_stroke(self.0);
                    } else {
                        for radius in [5., 10.] {
                            cairo_arc(self.0, 1., 0., radius, -0.8, 0.8);
                            cairo_stroke(self.0);
                        }
                    }
                }
                Brightness => {
                    self.pill(-6., -6., 12., 12.);
                    for i in 0..8 {
                        let (s, c) = (PI * i as f64 / 4.).sin_cos();
                        cairo_move_to(self.0, c * 9., s * 9.);
                        cairo_line_to(self.0, c * 12., s * 12.);
                    }
                    cairo_stroke(self.0);
                }
                Headphones => {
                    cairo_arc(self.0, 0., 0., 10.5, PI, 2. * PI);
                    cairo_stroke(self.0);
                    for dx in [-11.6, 5.6] {
                        self.round(dx, -1., 6., 11., 2.2);
                        self.fill();
                    }
                }
                Charging | Battery | Charged => {
                    self.round(-13., -7., 23., 14., 3.);
                    cairo_stroke(self.0);
                    self.pill(12.5, -3., 2.5, 6.);
                    self.round(-10., -4., 17. * event.percent as f64 / 100., 8., 1.);
                    self.fill();
                }
            }
            cairo_restore(self.0);
        }
        let start = CX - 84.;
        self.color(WHITE, 1.);
        self.text(
            tr(title),
            start,
            18.,
            if event.percent < 0 { 206. } else { 155. },
            14.,
            true,
        );
        if event.percent < 0 {
            self.color(DIM, 1.);
            self.text(
                if event.label.is_empty() {
                    tr("系统默认设备")
                } else {
                    &event.label
                },
                start,
                39.,
                207.,
                12.,
                false,
            );
        } else {
            self.color(accent, 1.);
            let value = format!("{}%", event.percent);
            self.text(
                &value,
                CX + 127. - value.len() as f64 * 10.,
                18.,
                54.,
                13.,
                true,
            );
            self.color(WHITE, 0.22);
            self.pill(start, 37., 210., 5.);
            self.color(accent, 1.);
            self.pill(start, 37., 210. * (event.percent as f64 / 100.).min(1.), 5.);
        }
    }
    fn waveform(&self, x: f64, y: f64, t: f64, playing: bool) {
        for i in 0..5 {
            let h = if playing {
                5. + (1. + (t * 6. + i as f64 * 2.35).sin()) * [3., 6., 7., 5., 3.][i]
            } else {
                4.
            };
            self.pill(x + i as f64 * 5., y - h * 0.5, 2.6, h);
        }
    }
    fn picture(&self, art: Option<&Art>, x: f64, y: f64, size: f64, kind: Picture) {
        unsafe {
            cairo_save(self.0);
            cairo_translate(self.0, x, y);
            cairo_scale(self.0, size / 100., size / 100.);
            self.round(
                0.,
                0.,
                100.,
                100.,
                if matches!(kind, Picture::Message | Picture::DemoMessage) {
                    28.
                } else {
                    16.
                },
            );
            cairo_clip(self.0);
            if let Some(a) = art {
                let w = gdk_pixbuf_get_width(a.pixbuf) as f64;
                let h = gdk_pixbuf_get_height(a.pixbuf) as f64;
                let sc = 100. / w.min(h);
                cairo_scale(self.0, sc, sc);
                cairo_set_source_surface(
                    self.0,
                    a.surface(),
                    (100. / sc - w) / 2.,
                    (100. / sc - h) / 2.,
                );
                cairo_paint_with_alpha(self.0, 1.);
            } else {
                match kind {
                    Picture::Sunset => self.sunset(),
                    Picture::Music => {
                        self.color((0.14, 0.13, 0.16), 1.);
                        cairo_paint_with_alpha(self.0, 1.);
                        self.color(WHITE, 0.9);
                        self.text("♫", 19., 50., 78., 58., true);
                    }
                    Picture::Message => {
                        self.color(BLUE, 1.);
                        self.pill(0., 0., 100., 100.);
                        self.color(WHITE, 1.);
                        self.round(20., 24., 60., 44., 14.);
                        self.fill();
                        self.polygon(&[(31., 63.), (31., 79.), (50., 63.)]);
                        self.color(BLUE, 1.);
                        for x in [33., 46., 59.] {
                            self.pill(x, 43., 8., 8.);
                        }
                    }
                    Picture::DemoMessage => {
                        self.color(BLUE, 1.);
                        self.pill(0., 0., 100., 100.);
                        self.color(WHITE, 1.);
                        self.polygon(&[
                            (18., 46.),
                            (82., 20.),
                            (68., 78.),
                            (45., 60.),
                            (67., 36.),
                            (36., 54.),
                        ]);
                    }
                }
            }
            cairo_restore(self.0);
        }
    }
    fn sunset(&self) {
        // Only for --demo. Real media always uses its own art or a neutral note.
        self.color((0.32, 0.17, 0.24), 1.);
        unsafe { cairo_paint_with_alpha(self.0, 1.) }
        self.glow(50., 56., 96., (1., 0.35, 0.05), 1.);
        self.color((1., 0.75, 0.26), 1.);
        self.pill(32., 32., 36., 36.);
        self.color((0.035, 0.14, 0.18), 1.);
        self.polygon(&[(0., 55.), (100., 55.), (100., 100.), (0., 100.)]);
        for i in 0..56 {
            let y = 55. + i as f64 * 0.83;
            self.color(
                if i % 3 == 0 {
                    (0.25, 0.46, 0.54)
                } else {
                    AMBER
                },
                0.88 - (y - 55.) * 0.012,
            );
            let w = (i * 13 % 24) as f64 + 2.;
            let x = if i % 3 == 0 {
                (i * 17 % 95) as f64
            } else {
                50. + (i as f64 * 2.).sin() * 14. - w / 2.
            };
            self.pill(x, y, w, 1.2);
        }
    }
    fn controls(&self, t: &Track, hot: Option<Hit>) {
        let y = BUTTON_Y;
        for (action, x, enabled) in [
            (Hit::Previous, CX - 64., t.can_prev),
            (Hit::Toggle, CX, t.can_pause),
            (Hit::Next, CX + 64., t.can_next),
        ] {
            if hot == Some(action) {
                self.color(WHITE, 0.12);
                self.pill(x - 20., y - 20., 40., 40.);
            }
            self.color(WHITE, if enabled { 1. } else { 0.32 });
            if action == Hit::Toggle {
                if t.playing {
                    for dx in [-9., 3.] {
                        self.round(x + dx, y - 11., 6., 22., 1.6);
                        self.fill();
                    }
                } else {
                    self.polygon(&[(x - 7., y - 11.), (x + 11., y), (x - 7., y + 11.)]);
                }
            } else {
                let d = if action == Hit::Next { 1. } else { -1. };
                self.polygon(&[(x - d * 7., y - 7.), (x + d * 5.5, y), (x - d * 7., y + 7.)]);
                self.pill(x + d * 6.5 - 1.3, y - 7., 2.6, 14.);
            }
        }
    }
}
enum Picture {
    Sunset,
    Music,
    Message,
    DemoMessage,
}

fn timestamp(seconds: f64) -> String {
    let seconds = seconds.max(0.) as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

impl View<'_> {
    pub(super) fn accent(&self, fallback: Rgb) -> Rgb {
        let style = &self.tools.hub.style;
        let next = style.accent.resolve(self.track.and(self.cover), fallback);
        if style.accent != crate::hub::Accent::Art || self.track.is_none() {
            return next;
        }
        let f = self.album_transition();
        if f >= 1. {
            return next;
        }
        let prev = style
            .accent
            .resolve(style.previous_cover.as_ref(), fallback);
        (
            prev.0 + (next.0 - prev.0) * f,
            prev.1 + (next.1 - prev.1) * f,
            prev.2 + (next.2 - prev.2) * f,
        )
    }
    pub(super) fn panel_ink(&self, accent: Rgb) -> (Rgb, Rgb, Rgb) {
        if self.mist() {
            return (material::INK, material::SLATE, material::PURPLE);
        }
        let color = if self.shape.layout == Layout::Vinyl {
            AMBER
        } else {
            accent
        };
        (WHITE, DIM, self.accent(color))
    }
    pub fn draw_projected(&self, ctx: Ptr, projection: Projection) {
        unsafe {
            cairo_save(ctx);
            cairo_translate(ctx, projection.x(0.), 0.);
            cairo_scale(ctx, projection.scale, projection.scale);
        }
        self.draw(ctx);
        unsafe { cairo_restore(ctx) };
    }

    pub fn draw(&self, ctx: Ptr) {
        let s = self.shape;
        if s.h < 0.5 || s.opacity < 0.001 {
            return;
        }
        let c = Canvas(ctx, false);
        if let Layout::Pair(pair) = s.layout {
            self.duet(&c, pair);
            return;
        }
        unsafe {
            cairo_save(ctx);
            let merging = s.split > 0. && s.seam.1 > 0.;
            if merging {
                cairo_push_group(ctx);
            }
            cairo_new_path(ctx);
            let height = s.h.ceil() as usize;
            for i in 0..=height {
                let y = (i as f64).min(s.h);
                cairo_line_to(ctx, CX + s.half_width(y), y);
            }
            for i in (0..=height).rev() {
                let y = (i as f64).min(s.h);
                cairo_line_to(ctx, CX - s.half_width(y), y);
            }
            cairo_close_path(ctx);
            let glass = self.tools.hub.style.theme == crate::hub::Theme::Glass;
            let liquid = self.tools.hub.style.theme == crate::hub::Theme::Liquid;
            let base = if liquid {
                (0.058, 0.055, 0.126)
            } else if glass {
                (0.075, 0.075, 0.105)
            } else {
                (0., 0., 0.)
            };
            let density = if liquid {
                match self.tools.hub.style.liquid_tone.as_str() {
                    "airy" => 0.49,
                    "ink" => 0.95,
                    _ => 0.72,
                }
            } else if glass {
                0.85
            } else {
                1.
            };
            if self.mist() {
                self.frost_surface(&c);
            } else {
                c.color(base, s.opacity * self.opacity * density);
            }
            cairo_fill_preserve(ctx);
            cairo_clip(ctx);
            if glass || liquid {
                self.glass_edges(&c, base, density);
            }
            if liquid {
                self.liquid_material(&c);
            }
            self.material(&c);
            if s.layout == Layout::Vinyl {
                self.deck(&c);
            }
            let pulse = self.pulse.filter(|_| self.motion_enabled());
            if let Some(pulse) = pulse {
                effects::paint(&c, pulse, self.time, s);
            }
            let reveal = pulse
                .map_or(1., |p| ((self.time - p.start - 0.03) / 0.23).clamp(0., 1.))
                .min(self.content_reveal());
            let merge = s.merge_fade();
            if reveal < 1. || merge.is_some() {
                cairo_push_group(ctx);
                let offset = pulse.map_or(0., |p| p.x * 0.20 * (1. - reveal).powi(2));
                cairo_translate(ctx, offset, 0.);
            }
            let c = Canvas(ctx, self.mist());
            if let Some(n) = self.notice {
                if s.layout == Layout::Vinyl {
                    self.vinyl_notice(&c, n);
                } else {
                    self.notice_text(&c, n, 328.);
                }
                self.snooze_row(&c, n);
            } else if let Some(event) = self.indicator {
                c.indicator(event, self.glow * s.opacity);
            } else if let Mode::Panel(panel) = self.mode {
                self.panel(&c, panel);
            } else if matches!(self.mode, Mode::AiSummary | Mode::AiAlert(_)) {
                self.usage_compact(&c);
            } else if self.mode == Mode::Summary {
                self.summary(&c);
            } else if let Mode::Live(p) | Mode::Toast(p) = self.mode {
                self.live(&c, p);
            } else if let Some(client) = self.chat_badge {
                let accent = match client {
                    Client::Wechat => (0.18, 0.91, 0.54),
                    Client::DingTalk => (0.23, 0.68, 1.),
                };
                c.glow(CX - 54., 19., 54., accent, self.glow * 0.6 * s.opacity);
                c.picture(self.icon, CX - 67., 7., 26., Picture::Message);
                c.color(WHITE, s.opacity);
                c.text(client.name(), CX - 29., 19., 79., 14., true);
                c.color(accent, s.opacity);
                c.pill(CX + 56., 16., 7., 7.);
            } else if let Some(t) = self.track.filter(|_| self.mode != Mode::Hidden) {
                match (self.mode, s.layout) {
                    (Mode::Expanded, Layout::Panorama) => self.adaptive_music(&c, t),
                    (Mode::Expanded, Layout::Liquid | Layout::Spectrum) => self.studio(&c, t),
                    (Mode::Expanded, Layout::Vinyl) => self.vinyl(&c, t),
                    (Mode::Compact, Layout::Vinyl) => self.mini_deck(&c, t),
                    (Mode::Compact, _)
                        if self.tools.hub.style.theme == crate::hub::Theme::Adaptive
                            || self.mist() =>
                    {
                        self.adaptive_music(&c, t)
                    }
                    _ => self.music(&c, t),
                }
                if self.mode == Mode::Expanded && s.detail > 0.85 && s.layout != Layout::Panorama {
                    let (x, y) = s.pin_center();
                    self.pin_button(&c, x, y);
                }
            }
            self.unread_glow(&c);
            self.feedback(&c);
            if reveal < 1. || merge.is_some() {
                cairo_pop_group_to_source(ctx);
                let alpha = reveal * reveal * (3. - 2. * reveal);
                if let Some((mid, reach, level)) = merge {
                    let fade = cairo_pattern_create_linear(mid - reach, 0., mid + reach, 0.);
                    let center = alpha * level;
                    for (stop, a) in [(0., alpha), (0.3, center), (0.7, center), (1., alpha)] {
                        cairo_pattern_add_color_stop_rgba(fade, stop, 1., 1., 1., a);
                    }
                    cairo_mask(ctx, fade);
                    cairo_pattern_destroy(fade);
                } else {
                    cairo_paint_with_alpha(ctx, alpha);
                }
            }
            if merging {
                cairo_pop_group_to_source(ctx);
                self.clip_merge(ctx);
                cairo_paint_with_alpha(ctx, 1.);
            }
            cairo_restore(ctx);
        }
    }

    fn music(&self, c: &Canvas, t: &Track) {
        let s = self.shape;
        let k = s.detail.clamp(0., 1.);
        let mix = |a: f64, b: f64| a + k * (b - a);
        let (warm, cool) = self.album_palette();
        let accent = self.accent((0.4 + 0.6 * warm.0, 0.4 + 0.6 * warm.1, 0.4 + 0.6 * warm.2));
        let left = CX - s.w * 0.5;
        let ax = left + mix(15., 21.);
        let size = mix(28., 78.);
        let ay = mix(6., 16.);
        c.glow(
            ax + size / 2.,
            ay + size * 0.83,
            mix(41., 145.),
            warm,
            self.glow * 0.86 * s.opacity,
        );
        c.glow(CX + s.w / 2. - 35., 38., 147., cool, self.glow * 0.48 * k);
        let style = &self.tools.hub.style;
        let motion = self.animate && !style.lite;
        let reveal = if motion && style.cover_at > 0. {
            ((self.time - style.cover_at) * style.speed / 0.24).clamp(0., 1.)
        } else {
            1.
        };
        unsafe {
            cairo_save(c.0);
            cairo_translate(c.0, ax + size / 2., ay + size / 2.);
            if motion && style.spinning && t.playing {
                cairo_new_path(c.0);
                cairo_arc(c.0, 0., 0., size / 2., 0., 2. * PI);
                cairo_clip(c.0);
                cairo_rotate(c.0, self.time * 0.27);
            }
            cairo_scale(c.0, 0.82 + reveal * 0.18, 0.82 + reveal * 0.18);
            cairo_translate(c.0, -ax - size / 2., -ay - size / 2.);
        }
        c.picture(
            self.cover,
            ax,
            ay,
            size,
            if t.art == "demo" {
                Picture::Sunset
            } else {
                Picture::Music
            },
        );
        self.dissolve_cover(c, |old| c.picture(Some(old), ax, ay, size, Picture::Music));
        unsafe {
            cairo_restore(c.0);
        }
        c.color(WHITE, s.opacity);
        let x = ax + size + mix(12., 11.);
        let wave = CX + s.w / 2. - mix(39., 91.);
        let title = self.title(t);
        let width = (wave - x - 9.).max(8.);
        let size = mix(14., 18.);
        let y = mix(19., 29.);
        if k > 0.95 {
            self.song_line(c, title, (x, y, width), size, false);
        } else {
            c.text(title, x, y, width, size, true);
        }
        c.color(accent, 1.);
        c.waveform(
            wave,
            mix(20., 35.),
            if self.motion_enabled() { self.time } else { 0. },
            t.playing,
        );
        if k < 0.15 {
            return;
        }
        self.subtitle(c, t, (x, 53., (wave - x - 4.).max(8.)), 13., DIM);
        let p = self.fraction(t);
        let y = SEEK_Y;
        let sx = SEEK_X;
        let bar = if self.drag.is_some() || matches!(self.hot, Some(Hit::Seek(_))) {
            5.
        } else {
            3.
        };
        c.color(WHITE, 0.26 * k);
        c.pill(sx, y - bar / 2., SEEK_W, bar);
        c.color(accent, k);
        c.pill(sx, y - bar / 2., SEEK_W * p, bar);
        if t.seekable() {
            c.color(WHITE, k);
            c.pill(sx + SEEK_W * p - 4.5, y - 4.5, 9., 9.);
        }
        c.color(DIM, k);
        let (start, end) = self.times(t);
        c.text(&start, sx, 97., 84., 11., false);
        c.text(
            &end,
            sx + SEEK_W - end.len() as f64 * 6.5,
            97.,
            80.,
            11.,
            false,
        );
        c.controls(t, self.hot);
        self.transport_modes(c, t);
        self.seek_hint(c, t, sx, y, SEEK_W);
    }
}

/// Pass only a 36px thumbnail to Shell. No media URLs or file paths leave the player.
pub fn thumbnail(art: Option<&Art>, demo: bool) -> String {
    if art.is_none() && !demo {
        return String::new();
    }
    unsafe {
        let surface = cairo_image_surface_create(0, 36, 36);
        let ctx = cairo_create(surface);
        if let Some(pic) = art.filter(|_| demo) {
            Canvas(ctx, false).cover(pic, (0., 0., 36., 36.), 7., 0.81);
        } else {
            Canvas(ctx, false).picture(art, 0., 0., 36., Picture::Sunset);
        }
        let buf = gdk_pixbuf_get_from_surface(surface, 0, 0, 36, 36);
        cairo_destroy(ctx);
        cairo_surface_destroy(surface);
        if buf.is_null() {
            return String::new();
        }
        let mut data = std::ptr::null_mut();
        let mut len = 0;
        let ok = gdk_pixbuf_save_to_buffer(
            buf,
            &mut data,
            &mut len,
            c"png".as_ptr(),
            NIL,
            std::ptr::null::<i8>(),
        );
        g_object_unref(buf);
        if ok == 0 {
            return String::new();
        }
        let raw = g_base64_encode(data, len);
        let icon = text(raw);
        g_free(raw.cast());
        g_free(data.cast());
        icon
    }
}

/// Render with exactly the same Cairo code path as the GTK drawing area.
pub fn render(dir: &Path, glow: f64) -> std::io::Result<()> {
    use crate::usage::{Record, Unit};
    if let Ok(lang) = std::env::var("ISLAND_RENDER_LANGUAGE") {
        crate::i18n::select(&lang);
    }
    std::fs::create_dir_all(dir)?;
    let track = Track::demo();
    let demo_art = Art::demo();
    let notice = Notice::demo();
    let mut tools = Tools::default();
    use crate::hub::Entry;
    tools.hub.at = 10_000;
    tools.hub.focus.running = true;
    tools.hub.focus.seconds = 1094;
    tools.hub.focus.total = 4320;
    tools.hub.clips.entries = vec![
        Entry::new("1", "RippleBar · GNOME", "", 9900),
        Entry::new("2", "https://github.com/jience/ripplebar", "", 9800),
        Entry::new("3", "Trip.pdf", "", 9600),
    ];
    tools.hub.devices.entries = vec![
        Entry::new("sink:1", "Studio Headphones", "✓", 0),
        Entry::new("bt:1", "Travel Buds", "82%", 0),
        Entry::new("sink:2", "HDMI-2", "", 0),
    ];
    tools.hub.agenda.entries = vec![
        Entry::new("evt:1", "10:30  Design review", "", 10300),
        Entry::new("todo:1", "□  Trip.pdf", "", 12000),
    ];
    tools.hub.transfers.entries = vec![
        Entry {
            progress: Some(0.68),
            ..Entry::new("1", "Ubuntu.iso", "", 9990)
        },
        Entry::new("2", "Trip.zip", "12 MB/s", 9990),
    ];
    tools.hub.media.entries = vec![Entry::new("demo", &track.title, "MPRIS", 0)];
    for percent in [
        14., 18., 19., 23., 20., 17., 25., 22., 27., 30., 51., 62., 45., 31., 26., 18., 20., 18.,
        20., 24., 20., 20., 23., 29., 34., 51., 68., 76., 52., 58., 42., 39., 41., 35., 21., 28.,
        23., 19., 26., 32.,
    ] {
        tools.monitor.history.push_back(crate::monitor::Sample {
            cpu: Some(percent / 100.),
            memory: Some((6.4, 16.)),
            rates: Some((3.2 * 1048576., 680. * 1024.)),
        });
    }
    let hint = Notice::chat(Client::Wechat);
    let ding = Notice::chat(Client::DingTalk);
    let ding_icon =
        crate::art::bytes(Client::DingTalk.icon(), false).and_then(|data| Art::decode(&data));
    let wechat_icon = crate::art::bytes("/usr/share/icons/hicolor/256x256/apps/wechat.png", false)
        .and_then(|data| Art::decode(&data));
    for (name, mode) in [
        ("compact", Mode::Compact),
        ("expanded", Mode::Expanded),
        ("expanded-no-art", Mode::Expanded),
        ("duet-compact", Mode::Compact),
        ("duet-player", Mode::Expanded),
        ("duet-focus", Mode::Panel(Panel::Focus)),
        ("duet-notice", Mode::Notice),
        ("duet-three", Mode::Notice),
        ("vinyl-compact", Mode::Compact),
        ("vinyl-player", Mode::Expanded),
        ("vinyl-focus", Mode::Panel(Panel::Focus)),
        ("vinyl-notice", Mode::Notice),
        ("files", Mode::Panel(Panel::Files)),
        ("files-full", Mode::Panel(Panel::Files)),
        ("files-selected", Mode::Panel(Panel::Files)),
        ("files-filter", Mode::Panel(Panel::Files)),
        ("files-drop", Mode::Panel(Panel::Files)),
        ("more", Mode::Panel(Panel::Files)),
        ("more-monitor", Mode::Panel(Panel::Monitor)),
        ("monitor", Mode::Panel(Panel::Monitor)),
        ("ai-empty", Mode::Panel(Panel::Usage)),
        ("focus", Mode::Panel(Panel::Focus)),
        ("clipboard", Mode::Panel(Panel::Clipboard)),
        ("inbox", Mode::Panel(Panel::Inbox)),
        ("inbox-later", Mode::Panel(Panel::Inbox)),
        ("inbox-edit", Mode::Panel(Panel::Inbox)),
        ("inbox-group", Mode::Panel(Panel::Inbox)),
        ("devices", Mode::Panel(Panel::Devices)),
        ("agenda", Mode::Panel(Panel::Agenda)),
        ("transfers", Mode::Panel(Panel::Transfers)),
        ("music-panel", Mode::Panel(Panel::Music)),
        ("focus-summary", Mode::Live(Panel::Focus)),
        ("weather-off", Mode::Panel(Panel::Weather)),
        ("weather", Mode::Panel(Panel::Weather)),
        ("weather-hourly", Mode::Panel(Panel::Weather)),
        ("weather-details", Mode::Panel(Panel::Weather)),
        ("weather-summary", Mode::Live(Panel::Weather)),
        ("duet-weather", Mode::Panel(Panel::Weather)),
        ("weather-stale", Mode::Panel(Panel::Weather)),
        ("ai-rings", Mode::Panel(Panel::Usage)),
        ("ai-list", Mode::Panel(Panel::Usage)),
        ("duet-ai", Mode::Panel(Panel::Usage)),
        ("duet-files", Mode::Panel(Panel::Files)),
        ("vinyl-ai", Mode::Panel(Panel::Usage)),
        ("vinyl-files", Mode::Panel(Panel::Files)),
        ("ai-detail", Mode::Panel(Panel::Detail(3))),
        ("ai-alert", Mode::AiAlert(3)),
        ("ai-summary", Mode::AiSummary),
        ("ai-auto", Mode::Panel(Panel::Usage)),
        ("ai-auto-list", Mode::Panel(Panel::Usage)),
        ("ai-windows", Mode::Panel(Panel::Detail(1))),
        ("ai-low-balance", Mode::AiAlert(3)),
        ("ai-balance", Mode::Panel(Panel::Detail(3))),
        ("summary", Mode::Summary),
        ("notification", Mode::Notice),
        ("wechat", Mode::Notice),
        ("wechat-badge", Mode::ChatBadge),
        ("dingtalk", Mode::Notice),
        ("dingtalk-badge", Mode::ChatBadge),
        ("volume", Mode::Indicator),
        ("muted", Mode::Indicator),
        ("brightness", Mode::Indicator),
        ("headphones", Mode::Indicator),
        ("charging", Mode::Indicator),
        ("dashboard", Mode::Panel(Panel::Dashboard)),
        ("dashboard-next", Mode::Panel(Panel::Dashboard)),
        ("dashboard-summary", Mode::Live(Panel::Dashboard)),
        ("duet-dashboard", Mode::Panel(Panel::Dashboard)),
        ("mist-dashboard", Mode::Panel(Panel::Dashboard)),
        ("mist-files", Mode::Panel(Panel::Files)),
        ("mist-player", Mode::Expanded),
        ("music-sources", Mode::Panel(Panel::Music)),
        ("music-lyrics", Mode::Expanded),
        ("spectrum-particles", Mode::Expanded),
        ("spectrum-liquid", Mode::Expanded),
    ] {
        if name == "weather-off" {
            tools.hub.weather = Default::default();
        } else if matches!(
            mode,
            Mode::Panel(Panel::Weather) | Mode::Live(Panel::Weather)
        ) {
            weather::demo(&mut tools.hub, name == "weather-stale");
            tools.hub.weather_cities = 3;
            tools.hub.weather.page = match name {
                "weather-hourly" => 1,
                "weather-details" => 5,
                _ => 0,
            };
        }
        if name == "ai-rings" {
            // Explicitly synthetic. Never include the user's records in gallery renders.
            tools.usage.records = [
                Some(Record {
                    unit: Unit::Session,
                    reset: 5040,
                    ..Record::manual(68.)
                }),
                Some(Record {
                    unit: Unit::Weekly,
                    reset: 172800,
                    ..Record::manual(42.)
                }),
                Some(Record {
                    unit: Unit::Requests,
                    used: 12.,
                    limit: 50.,
                    reset: 46000,
                    ..Record::manual(24.)
                }),
                Some(Record {
                    unit: Unit::Cny,
                    used: 24.,
                    limit: 30.,
                    reset: 590000,
                    history: std::array::from_fn(|i| {
                        [1.1, 1.8, 0.8, 2.1, 1.2, 1.4, 2.4]
                            .get(i.wrapping_sub(23))
                            .copied()
                    }),
                    updated: 0,
                    weekly: None,
                }),
            ];
        }
        if name == "ai-auto" {
            for service in &mut tools.usage.services {
                service.auto = true;
            }
            tools.usage.at = 600;
            for r in tools.usage.records.iter_mut().flatten() {
                r.updated = 480;
            }
            let records = &mut tools.usage.records;
            let codex = records[1].as_mut().unwrap();
            codex.unit = Unit::Session;
            codex.reset = 12660;
            codex.weekly = Some((61., 186000));
            codex.history[23..].copy_from_slice(&[22., 28., 55., 36., 72., 40., 42.].map(Some));
            records[0].as_mut().unwrap().unit = Unit::Context;
            records[2].as_mut().unwrap().unit = Unit::Turns;
            let balance = records[3].as_mut().unwrap();
            balance.unit = Unit::BalanceCny;
            balance.limit = 1.;
            balance.used = 122.48;
            balance.history[23..]
                .copy_from_slice(&[130., 129., 128.75, 126., 125., 124., 122.48].map(Some));
        }
        tools.usage.list = matches!(name, "ai-list" | "duet-ai" | "vinyl-ai" | "ai-auto-list");
        tools.hub.more_cursor = name.starts_with("more").then_some(0);
        tools.shelf.selected = if name == "files-selected" {
            tools.shelf.paths.iter().take(2).cloned().collect()
        } else {
            Vec::new()
        };
        if name == "files-full" {
            tools.shelf.paths = ["旅行计划.pdf", "海边.png", "清单.xlsx", "相册.zip"]
                .map(Into::into)
                .to_vec();
        }
        tools.hub.style.theme = if name.starts_with("mist-") {
            crate::hub::Theme::Mist
        } else if name.starts_with("vinyl-") {
            crate::hub::Theme::Vinyl
        } else {
            crate::hub::Theme::Adaptive
        };
        tools.hub.focus.started = name.starts_with("duet-");
        tools.hub.style.duet = name.starts_with("duet-");
        tools.shelf.filter_menu = name == "files-filter";
        tools.shelf.dragging = name == "files-drop";
        tools.shelf.incoming = tools.shelf.dragging.then_some(3);
        if matches!(
            name,
            "files-selected" | "duet-files" | "mist-files" | "files-drop" | "files-filter"
        ) {
            preview::files_demo(&mut tools);
        }
        tools.hub.reminders = Default::default();
        if name.starts_with("inbox") {
            inbox::demo(&mut tools.hub, name);
        }
        if matches!(
            mode,
            Mode::Panel(Panel::Dashboard) | Mode::Live(Panel::Dashboard)
        ) && !name.starts_with("more")
        {
            dashboard::demo(&mut tools);
            tools.hub.dashboard.page = usize::from(name == "dashboard-next");
        }
        if let Some(style) = name.strip_prefix("spectrum-") {
            tools.hub.style.spectrum_enabled = true;
            tools.hub.style.spectrum_style = style.into();
            tools.hub.style.spectrum = Some(crate::spectrum::demo(1.));
        }
        if matches!(name, "music-sources" | "music-lyrics") {
            preview::music_demo(&mut tools.hub, name, &track);
        }
        let media = matches!(mode, Mode::Compact | Mode::Expanded)
            || matches!(name, "duet-focus" | "duet-three");
        tools.sync_dashboard_sources(media);
        let shape = Shape::presented(mode, tools.hub.layout(mode, media));
        let event = Indicator::new(1, name, 68, "Studio Headphones".into());
        let path = dir.join(format!("{name}.png"));
        unsafe {
            let surface = cairo_image_surface_create(0, WIDTH * 3, (shape.h as i32 + 10) * 3);
            let ctx = cairo_create(surface);
            cairo_scale(ctx, 3., 3.);
            View {
                pulse: None,
                mode,
                tools: &tools,
                opacity: 1.,
                shape,
                track: (media || mode == Mode::Panel(Panel::Music)).then_some(&track),
                cover: if media && name != "expanded-no-art" {
                    demo_art.as_ref()
                } else {
                    None
                },
                notice: match name {
                    "wechat" => Some(&hint),
                    "dingtalk" => Some(&ding),
                    "notification" | "duet-notice" | "duet-three" | "vinyl-notice" => Some(&notice),
                    _ => None,
                },
                chat_badge: match name {
                    "wechat-badge" => Some(Client::Wechat),
                    "dingtalk-badge" => Some(Client::DingTalk),
                    _ => None,
                },
                indicator: event.as_ref(),
                icon: if name.starts_with("wechat") {
                    wechat_icon.as_ref()
                } else if name.starts_with("dingtalk") {
                    ding_icon.as_ref()
                } else {
                    None
                },
                time: 0.,
                animate: true,
                drag: None,
                volume_drag: None,
                glow,
                hot: None,
            }
            .draw(ctx);
            let status =
                cairo_surface_write_to_png(surface, string(&path.to_string_lossy()).as_ptr());
            cairo_destroy(ctx);
            cairo_surface_destroy(surface);
            if status != 0 {
                return Err(std::io::Error::other(format!(
                    "PNG write failed: {}",
                    path.display()
                )));
            }
        }
    }
    Ok(())
}
