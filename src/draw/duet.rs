//! Adaptive companions keep the same material and foreground as the main view.
//! The outer transform and clip are shared with the Wayland input region.
use super::*;
use crate::hub::clock;

impl View<'_> {
    pub(super) fn duet(&self, c: &Canvas, pair: Pair) {
        let cr = c.0;
        let geometry = PairGeometry::new(self.shape, pair);
        let (sx, sy) = geometry.scale;
        if sx < 0.001 || sy < 0.001 {
            return;
        }
        unsafe {
            cairo_save(cr);
            cairo_translate(cr, CX * (1. - sx), 0.);
            cairo_scale(cr, sx, sy);
            let mut companion = Vec::new();
            for (i, card) in geometry.cards.into_iter().flatten().enumerate() {
                let Card {
                    x, y, w, h, part, ..
                } = card;
                cairo_save(cr);
                cairo_translate(cr, geometry.shifts[i], 0.);
                // Clip the composite once. Repeatedly clipping the material,
                // tint and text would brighten translucent edge pixels.
                let blending = i < 2 && self.shape.fluid && self.shape.split < 1.;
                if blending {
                    cairo_new_path(cr);
                    cairo_rectangle(cr, x - card.r - 10., y - 1., w + 2. * card.r + 20., h + 2.);
                    cairo_clip(cr);
                    cairo_push_group(cr);
                } else {
                    c.round(x, y, w, h, card.r);
                    cairo_clip(cr);
                }
                let opacity = self.opacity * self.shape.opacity.clamp(0., 1.);
                if part == Part::Focus {
                    c.gradient(
                        (x, y),
                        (x + w, y + h),
                        &[
                            (0., (0.935, 0.904, 1.), opacity),
                            (0.55, (0.845, 0.766, 1.), opacity),
                            (1., (0.758, 0.648, 0.988), opacity),
                        ],
                    );
                } else {
                    c.gradient(
                        (x, y),
                        (x + w, y + h),
                        &[
                            (0., (0.050, 0.050, 0.078), opacity),
                            (1., (0.129, 0.104, 0.183), opacity),
                        ],
                    );
                }
                cairo_paint_with_alpha(cr, 1.);
                if i == 1 && part == Part::Focus && self.shape.fluid && self.shape.split < 0.8 {
                    // Carry the dark surface across the neck until the timer separates.
                    let blend = opacity * (1. - (self.shape.split / 0.8).powi(3));
                    let ink = (0.10, 0.084, 0.15);
                    c.gradient(
                        (x, y),
                        (x + 0.38 * w, y),
                        &[(0., ink, blend), (1., ink, 0.)],
                    );
                    cairo_paint_with_alpha(cr, 1.);
                }
                if matches!(part, Part::Panel | Part::Player | Part::Notice) {
                    cairo_save(cr);
                    cairo_translate(cr, x + w / 2. - CX, y);
                    self.material(c);
                    cairo_restore(cr);
                }
                if part == Part::Player && pair == Pair::Player {
                    self.panorama_backdrop(c);
                }
                if let Some(pulse) = self.pulse.filter(|_| self.motion_enabled()) {
                    cairo_save(cr);
                    effects::paint(c, pulse, self.time, self.shape);
                    cairo_restore(cr);
                }
                let mut reveal = if part == Part::Notice || self.mode != Mode::Notice && i == 0 {
                    self.content_reveal()
                } else {
                    1.
                };
                if i == 1 && self.shape.fluid && self.motion_enabled() {
                    reveal = reveal.min((1.4 * self.shape.split).clamp(0., 1.));
                }
                if reveal < 1. {
                    cairo_push_group(cr);
                }
                match part {
                    Part::Panel => {
                        cairo_save(cr);
                        cairo_translate(cr, x + w / 2. - CX, y);
                        if let Mode::Panel(panel) = self.mode {
                            self.panel(c, panel);
                        }
                        cairo_restore(cr);
                    }
                    Part::Player => {
                        if let Some(track) = self.track {
                            if self.shape.layout.has_spectrum() {
                                self.studio(c, track)
                            } else {
                                self.panorama(c, track)
                            }
                            if self.shape.layout.has_spectrum() {
                                let (px, py) = self.shape.pin_center();
                                self.pin_button(c, px, py);
                            }
                        }
                    }
                    Part::Focus => self.timer_card(c, card),
                    Part::Music => {
                        if let Some(track) = self.track {
                            self.music_card(c, card, track)
                        }
                    }
                    Part::Notice => {
                        if let Some(n) = self.notice {
                            cairo_save(cr);
                            cairo_translate(cr, x + w / 2. - CX, y + (h - 103.) / 2.);
                            self.notice_text(c, n, w);
                            cairo_restore(cr);
                            self.snooze_row(c, n);
                        }
                    }
                }
                if reveal < 1. {
                    cairo_pop_group_to_source(cr);
                    cairo_paint_with_alpha(cr, reveal * reveal * (3. - 2. * reveal));
                }
                if self.motion_enabled() {
                    if let Some((px, py, t)) = self.tools.hub.style.clicked {
                        let u = (self.time - t) / 0.23;
                        if (0. ..1.).contains(&u) {
                            let (px, py) = self.shape.logical(px, py);
                            c.color(WHITE, 0.38 * (1. - u));
                            c.ring(px, py, 3. + 19. * u, 1., 1.8);
                        }
                    }
                }
                if blending {
                    cairo_pop_group_to_source(cr);
                    self.card_path(c, &geometry, i, card, &mut companion);
                    cairo_fill(cr);
                }
                cairo_restore(cr);
            }
            cairo_restore(cr);
        }
    }

    fn timer_card(&self, c: &Canvas, card: Card) {
        let Card { x, y, w, h, .. } = card;
        let mid = x + w / 2.;
        let f = &self.tools.hub.focus;
        let time = clock(f.seconds);
        let progress = 1. - (f.seconds as f64 / f.duration().max(1) as f64).min(1.);
        let label = if !f.running {
            "已暂停"
        } else if f.on_break {
            "休息"
        } else {
            "专注中"
        };
        let accent = material::PLUM;
        c.glow(x + 6., y + h, w, (0.99, 0.77, 0.96), self.glow * 0.60);
        if h < 55. {
            c.color(accent, 0.18);
            c.ring(x + 21., y + 22., 8., 1., 3.);
            c.color(accent, 1.);
            c.ring(x + 21., y + 22., 8., progress, 3.);
            c.color(accent, 1.);
            c.centered(&time, x + 64., y + 21., 67., 16., true);
        } else if h < 100. {
            c.color(accent, 1.);
            c.centered(tr(label), mid, y + 22., w - 8., 12., true);
            c.color(accent, 1.);
            c.centered(&time, mid, y + 51., w - 10., 25., true);
        } else {
            c.color(accent, 1.);
            c.symbol(Panel::Focus, mid, y + h * 0.115);
            c.centered(tr(label), mid, y + h * 0.24, w - 8., 12., true);
            let size = if time.len() > 5 { w * 0.169 } else { w * 0.237 };
            c.centered(&time, mid, y + h * 0.413, w - 8., size, true);
            let length = w * 0.72;
            for i in 0..25 {
                let tall = if i % 6 == 0 { 17. } else { 11. };
                c.color(
                    accent,
                    if (i as f64) < progress * 25. {
                        0.97
                    } else {
                        0.24
                    },
                );
                c.pill(
                    mid - length / 2. + i as f64 * length / 24. - 1.,
                    y + h * 0.593 - tall / 2.,
                    2.,
                    tall,
                );
            }
            if let Some((px, py, r)) = card.timer_control() {
                let hot = self.hot == Some(Hit::Tool(crate::tools::Action::ToggleFocus));
                let r = if hot { r + 1.5 } else { r };
                c.color(accent, 1.);
                c.pill(px - r, py - r, 2. * r, 2. * r);
                c.color(WHITE, 1.);
                c.transport(Hit::Toggle, px, py, f.running, 0.84);
            }
        }
    }
    fn music_card(&self, c: &Canvas, card: Card, t: &Track) {
        let Card { x, y, w, h, .. } = card;
        let accent = self.accent(material::LAVENDER);
        c.glow(x + 20., y + 12., w, accent, self.glow * 0.22);
        if h < 55. {
            self.art_tile(c, t, x + 7., y + 6., 32.);
            c.color(WHITE, 1.);
            self.song_line(c, self.title(t), (x + 48., y + 14., 90.), 12.5, false);
            c.color(DIM, 1.);
            c.text(
                if t.paused { tr("已暂停") } else { &t.artist },
                x + 48.,
                y + 28.,
                91.,
                10.,
                false,
            );
            if t.length > 0. {
                c.color(accent, 0.85);
                c.pill(x + 48., y + 36., 88. * self.fraction(t), 1.6);
            }
            c.color(accent, 1.);
            c.waveform(
                x + w - 37.,
                y + 22.,
                if self.motion_enabled() { self.time } else { 0. },
                t.playing,
            );
        } else if h < 100. {
            self.art_tile(c, t, x + 12., y + 18., 44.);
            c.color(WHITE, if t.can_pause { 1. } else { 0.32 });
            c.transport(Hit::Toggle, x + 91., y + 40., t.playing, 1.);
        } else {
            let mid = x + w / 2.;
            let size = w - 24.;
            let top = y + (h - 170.) / 2. + 7.;
            self.art_tile(c, t, x + 12., top, size);
            c.color(WHITE, 1.);
            c.centered(self.title(t), mid, top + size + 17., w - 14., 13., true);
            c.color(DIM, 1.);
            c.centered(&t.artist, mid, top + size + 36., w - 12., 11., false);
            for (hit, dx, enabled) in [
                (Hit::Previous, -32., t.can_prev),
                (Hit::Toggle, 0., t.can_pause),
                (Hit::Next, 32., t.can_next),
            ] {
                c.color(
                    if self.hot == Some(hit) { accent } else { WHITE },
                    if enabled { 1. } else { 0.35 },
                );
                c.transport(
                    hit,
                    mid + dx,
                    y + h - 28.,
                    t.playing,
                    0.83 * self.hover_scale(hit),
                );
            }
        }
    }
}
