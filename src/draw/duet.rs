//! Separate live cards on one Wayland surface. No pixels or input in the gaps.
use super::player::{INK, PURPLE};
use super::*;
use crate::hub::clock;

const MUTED: Rgb = (0.36, 0.33, 0.49);

impl View<'_> {
    pub(super) fn accent(&self, fallback: Rgb, light: bool) -> Rgb {
        self.tools
            .hub
            .style
            .accent
            .resolve(self.track.and(self.cover), fallback, light)
    }
    pub(super) fn light_panel(&self) -> bool {
        matches!(
            self.shape.layout,
            Layout::Pair(Pair::Tools(Panel::Focus | Panel::Files | Panel::Usage, _))
        ) && self.tools.hub.more_cursor.is_none()
    }
    pub(super) fn panel_ink(&self, accent: Rgb) -> (Rgb, Rgb, Rgb) {
        if self.light_panel() {
            (INK, MUTED, self.accent(PURPLE, true))
        } else if self.shape.layout == Layout::Vinyl {
            (WHITE, DIM, self.accent(AMBER, false))
        } else {
            (WHITE, DIM, self.accent(accent, false))
        }
    }
    pub(super) fn duet(&self, c: &Canvas, pair: Pair) {
        let cr = c.0;
        let (sx, sy) = self.shape.transform();
        if sx < 0.001 || sy < 0.001 {
            return;
        }
        unsafe {
            cairo_save(cr);
            cairo_translate(cr, CX * (1. - sx), 0.);
            cairo_scale(cr, sx, sy);
            for (i, card) in pair.cards().into_iter().flatten().enumerate() {
                let Card {
                    x,
                    y,
                    w,
                    h,
                    r,
                    part,
                } = card;
                let light = part != Part::Panel || self.light_panel();
                cairo_save(cr);
                cairo_translate(cr, self.shape.card_shift(i), 0.);
                c.round(x, y, w, h, r);
                cairo_clip(cr);
                cairo_push_group(cr);
                let (a, b) = match part {
                    Part::Focus => ((0.88, 0.83, 1.), (0.68, 0.62, 0.98)),
                    Part::Music if h > 55. => ((1., 0.96, 0.90), (1., 0.83, 0.78)),
                    Part::Panel if !light => ((0.085, 0.076, 0.131), (0.026, 0.023, 0.041)),
                    _ => ((0.99, 0.98, 1.), (0.87, 0.85, 0.99)),
                };
                c.gradient((x, y), (x + w, y + h), &[(0., a, 1.), (1., b, 1.)]);
                cairo_paint_with_alpha(cr, 1.);
                if let Some(pulse) = self.pulse.filter(|_| self.motion_enabled()) {
                    // Keep hover ripples clipped to each card, including during the split.
                    cairo_save(cr);
                    effects::paint(c, pulse, self.time, self.shape);
                    cairo_restore(cr);
                }
                if part == Part::Panel {
                    cairo_save(cr);
                    cairo_translate(cr, x + w / 2. - CX, y);
                    if let Mode::Panel(panel) = self.mode {
                        self.panel(c, panel);
                    }
                    if self.tools.shelf.dragging {
                        c.color((0.10, 0.38, 0.85), 0.97);
                        cairo_paint_with_alpha(cr, 0.97);
                        c.color(WHITE, 1.);
                        c.centered(tr("松开即可暂存"), CX, h / 2., 278., 16., true);
                    }
                    cairo_restore(cr);
                } else {
                    match part {
                        Part::Player => {
                            if let Some(t) = self.track {
                                self.paired_player(c, card, t)
                            }
                        }
                        Part::Focus => self.timer_card(c, card),
                        Part::Music => {
                            if let Some(t) = self.track {
                                self.music_card(c, card, t)
                            }
                        }
                        Part::Notice => {
                            if let Some(n) = self.notice {
                                self.message_card(c, card, n)
                            }
                        }
                        Part::Panel => unreachable!(),
                    }
                }
                c.color(WHITE, if light { 0.46 } else { 0.11 });
                c.round(x + 0.6, y + 0.6, w - 1.2, h - 1.2, r - 0.6);
                cairo_set_line_width(cr, 1.2);
                cairo_stroke(cr);
                if self.motion_enabled() {
                    if let Some((px, py, t)) = self.tools.hub.style.clicked {
                        let u = (self.time - t) / 0.21;
                        if (0. ..1.).contains(&u) {
                            c.color(PURPLE, 0.36 * (1. - u));
                            c.ring(px, py, 3. + 19. * u, 1., 1.5);
                        }
                    }
                }
                cairo_pop_group_to_source(cr);
                cairo_paint_with_alpha(cr, (self.opacity * self.shape.opacity).clamp(0., 1.));
                cairo_restore(cr);
            }
            cairo_restore(cr);
        }
    }
    fn paired_player(&self, c: &Canvas, card: Card, t: &Track) {
        let (x, y) = (card.x, card.y);
        let ctl = PlayerControls::new(self.shape.layout).unwrap();
        c.glow(x, y, 165., (1., 0.64, 0.46), 0.25);
        self.art_tile(c, t, x + 18., y + 17., 67.);
        c.color(INK, 1.);
        self.song_line(c, self.title(t), (x + 99., y + 38., 136.), 18., false);
        c.color(MUTED, 1.);
        c.text(self.subtitle(t), x + 99., y + 62., 136., 13., false);
        c.color(PURPLE, 1.);
        c.waveform(
            x + 250.,
            y + 44.,
            if self.motion_enabled() { self.time } else { 0. },
            t.playing,
        );
        let primary = self.accent(PURPLE, true);
        self.timeline(c, t, ctl, primary, primary);
        let (a, b) = self.times(t);
        c.color(MUTED, 1.);
        c.text(&a, x + 19., ctl.y, 46., 11.5, true);
        c.label(&b, (x + card.w - 65., ctl.y, 46.), 11.5, true, 2);
        self.player_buttons(c, t, ctl, (INK, primary, WHITE));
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
        let radius = (w * 0.31).min(47.);
        c.glow(x + 10., y + h - 5., w, WHITE, 0.20);
        if h < 55. {
            c.color(WHITE, 0.60);
            c.ring(x + 21., y + 22., 8., 1., 3.);
            c.color(PURPLE, 1.);
            c.ring(x + 21., y + 22., 8., progress, 3.);
            c.color(INK, 1.);
            c.centered(&time, x + 64., y + 21., 67., 16., true);
        } else if h < 100. {
            c.color(MUTED, 1.);
            c.centered(tr(label), mid, y + 22., w - 8., 12., true);
            c.color(INK, 1.);
            c.centered(&time, mid, y + 51., w - 10., 25., true);
        } else {
            let cy = y + h / 2.;
            c.color(INK, 0.82);
            c.centered(tr(label), mid, y + h * 0.13, w - 6., 12., true);
            c.color(WHITE, 0.60);
            c.ring(mid, cy, radius, 1., 5.4);
            c.color(PURPLE, 1.);
            c.ring(mid, cy, radius, progress, 5.4);
            c.color(INK, 1.);
            c.centered(
                &time,
                mid,
                cy,
                radius * 1.95,
                if w > 135. { 23. } else { 16. },
                true,
            );
            c.color(MUTED, 1.);
            c.centered(
                &format!("{} min", f.total / 60),
                mid,
                y + h * 0.87,
                w - 6.,
                12.,
                true,
            );
        }
    }
    fn music_card(&self, c: &Canvas, card: Card, t: &Track) {
        let Card { x, y, w, h, .. } = card;
        if h < 55. {
            self.art_tile(c, t, x + 7., y + 6., 32.);
            c.color(INK, 1.);
            c.text(self.title(t), x + 48., y + 21., 91., 14., true);
            c.color(PURPLE, 1.);
            c.waveform(
                x + w - 37.,
                y + 22.,
                if self.motion_enabled() { self.time } else { 0. },
                t.playing,
            );
        } else if h < 100. {
            self.art_tile(c, t, x + 12., y + 18., 44.);
            c.color(INK, 1.);
            c.transport(Hit::Toggle, x + 91., y + 40., t.playing, 1.);
        } else {
            let mid = x + w / 2.;
            let size = w - 24.;
            let top = y + (h - 170.) / 2. + 7.;
            self.art_tile(c, t, x + 12., top, size);
            c.color(INK, 1.);
            c.centered(self.title(t), mid, top + size + 17., w - 14., 13., true);
            c.color(MUTED, 1.);
            c.centered(&t.artist, mid, top + size + 36., w - 12., 11., false);
            for (hit, dx, enabled) in [
                (Hit::Previous, -32., t.can_prev),
                (Hit::Toggle, 0., t.can_pause),
                (Hit::Next, 32., t.can_next),
            ] {
                c.color(INK, if enabled { 1. } else { 0.29 });
                c.transport(hit, mid + dx, y + h - 28., t.playing, 0.83);
            }
        }
    }
    fn message_card(&self, c: &Canvas, card: Card, n: &Notice) {
        let Card { x, y, w, h, .. } = card;
        c.picture(
            self.icon,
            x + 17.,
            y + (h - 40.) / 2.,
            40.,
            if n.icon == "demo" {
                Picture::DemoMessage
            } else {
                Picture::Message
            },
        );
        c.color(INK, 1.);
        c.text(&n.title, x + 71., y + h / 2. - 13., w - 138., 15., true);
        c.color(MUTED, 1.);
        c.label(
            tr("刚刚"),
            (x + w - 65., y + h / 2. - 13., 48.),
            11.,
            false,
            2,
        );
        c.color(INK, 0.89);
        c.text(&n.body, x + 71., y + h / 2. + 12., w - 87., 13.4, false);
    }
    pub(super) fn focus_with_music(&self, c: &Canvas) {
        let f = &self.tools.hub.focus;
        c.color(PURPLE, 1.);
        c.text(
            tr(if f.on_break { "休息" } else { "专注计时" }),
            88.,
            62.,
            146.,
            13.,
            true,
        );
        c.color(MUTED, 1.);
        c.label(
            &format!("{}  {} min", tr("今日专注"), f.total / 60),
            (225., 62., 198.),
            12.,
            false,
            2,
        );
        c.color(INK, 1.);
        c.text(&clock(f.seconds), 84., 110., 320., 60., true);
        let value = 1. - f.seconds as f64 / f.duration().max(1) as f64;
        for i in 0..48 {
            let h = if i % 3 == 0 { 19. } else { 11. };
            c.color(PURPLE, if i as f64 / 48. < value { 1. } else { 0.19 });
            c.pill(89. + i as f64 * 7., 152. - h / 2., 4., h);
        }
    }
}
