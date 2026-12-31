use super::*;
use crate::{
    hub::{self, Theme},
    tools::{Action, PANEL_PIN_X, PANEL_SETTINGS_X},
};

const AQUA: Rgb = (0.36, 0.87, 0.96);
const MINT: Rgb = (0.36, 0.91, 0.69);
const LILAC: Rgb = (0.72, 0.63, 1.);
fn tint(p: Panel) -> Rgb {
    match p {
        Panel::Files | Panel::Clipboard => AQUA,
        Panel::Focus | Panel::Music => AMBER,
        Panel::Devices | Panel::Transfers | Panel::Dashboard => MINT,
        Panel::Inbox => (0.41, 0.71, 1.),
        Panel::Weather => weather::SKY,
        _ => LILAC,
    }
}
impl Canvas {
    pub(super) fn stroke(&self, pts: &[(f64, f64)]) {
        unsafe {
            cairo_new_path(self.0);
            for &(x, y) in pts {
                cairo_line_to(self.0, x, y);
            }
            cairo_stroke(self.0);
        }
    }
    pub(super) fn ring(&self, x: f64, y: f64, r: f64, f: f64, w: f64) {
        if f <= 0. {
            return;
        }
        unsafe {
            cairo_new_path(self.0);
            cairo_set_line_cap(self.0, 1);
            cairo_set_line_width(self.0, w);
            cairo_arc(self.0, x, y, r, -FRAC_PI_2, PI * (f.min(1.) * 2. - 0.5));
            cairo_stroke(self.0);
        }
    }
    pub(super) fn symbol(&self, p: Panel, x: f64, y: f64) {
        let cr = self.0;
        unsafe {
            cairo_save(cr);
            cairo_new_path(cr);
            cairo_translate(cr, x, y);
            cairo_set_line_cap(cr, 1);
            cairo_set_line_width(cr, 1.45);
            match p {
                Panel::Dashboard => {
                    self.fill_box(-7., -6.5, 6., 13., 2.);
                    self.fill_box(1., -6.5, 6., 5.5, 1.6);
                    self.fill_box(1., 1., 6., 5.5, 1.6);
                }
                Panel::Files => {
                    self.stroke(&[
                        (-7., 5.),
                        (-7., -5.),
                        (-2., -5.),
                        (0., -3.),
                        (7., -3.),
                        (7., 5.),
                        (-7., 5.),
                    ]);
                    self.stroke(&[(-6., -1.), (6., -1.)]);
                }
                Panel::Clipboard => {
                    self.round(-5.5, -5.5, 11., 13., 2.);
                    cairo_stroke(cr);
                    self.pill(-3., -7., 6., 3.);
                    self.pill(-3., -0.5, 6., 1.3);
                    self.pill(-3., 2.5, 4., 1.3);
                }
                Panel::Focus => {
                    self.ring(0., 1., 5.9, 1., 1.45);
                    self.stroke(&[(-2., -7.), (2., -7.)]);
                    self.stroke(&[(0., 1.), (2., -2.)]);
                }
                Panel::Monitor => self.stroke(&[
                    (-7., 1.),
                    (-4., 1.),
                    (-1.5, -6.),
                    (1.6, 6.),
                    (4., -1.),
                    (7., -1.),
                ]),
                Panel::Inbox => {
                    self.round(-7., -5.5, 14., 10., 3.);
                    cairo_stroke(cr);
                    self.stroke(&[(-4., 5.), (-4., 7.), (-1., 5.)]);
                    self.pill(-4., -1., 8., 1.3);
                }
                Panel::Music => {
                    self.stroke(&[(-3., 4.), (-3., -5.), (6., -7.), (6., 2.)]);
                    self.pill(-7., 2., 4.8, 4.3);
                    self.pill(2., 0., 4.8, 4.3);
                }
                Panel::Agenda => {
                    self.round(-6.5, -5., 13., 12., 2.);
                    cairo_stroke(cr);
                    self.stroke(&[(-6., -1.), (6., -1.)]);
                    for i in [-4., 4.] {
                        self.pill(i - 0.8, -7., 1.6, 4.);
                    }
                    self.pill(-3.5, 1.5, 3., 3.);
                }
                Panel::Weather => self.sky_icon(2, true, (0., 0.), 17.),
                Panel::Usage | Panel::Detail(_) => {
                    for i in 0..3 {
                        let d = 4.6 + i as f64 * 1.5;
                        self.ring(0., 0., d, 0.25, 1.75);
                        cairo_rotate(cr, 2. * PI / 3.);
                    }
                    self.pill(-1.5, -1.5, 3., 3.);
                }
                Panel::Launcher => {
                    for dx in [-7., 1.] {
                        for dy in [-7., 1.] {
                            self.fill_box(dx, dy, 6., 6., 1.5);
                        }
                    }
                }
                Panel::Devices => {
                    cairo_arc(cr, 0., 0., 6.1, PI, 2. * PI);
                    cairo_stroke(cr);
                    self.pill(-7., -1., 3.8, 7.);
                    self.pill(3.2, -1., 3.8, 7.);
                }
                Panel::Transfers => {
                    self.stroke(&[(0., -7.), (0., 3.)]);
                    self.stroke(&[(-4., -1.), (0., 3.), (4., -1.)]);
                    self.stroke(&[(-6., 4.), (-6., 6.), (6., 6.), (6., 4.)]);
                }
            }
            cairo_restore(cr);
        }
    }
}
impl View<'_> {
    pub(super) fn material(&self, c: &Canvas) {
        let h = &self.tools.hub;
        let color = match self.mode {
            Mode::Panel(p) | Mode::Live(p) | Mode::Toast(p) => tint(p),
            Mode::Notice | Mode::ChatBadge => self.icon.map_or(BLUE, |a| a.color),
            Mode::Expanded | Mode::Compact => self.cover.map_or(AMBER, |a| a.color),
            _ => return,
        };
        if h.style.theme == Theme::Mist {
            c.glow(
                CX - self.shape.w * 0.4,
                self.shape.h,
                self.shape.w * 0.69,
                (0.55, 0.79, 1.),
                0.27 * self.opacity * self.shape.opacity,
            );
            c.glow(
                CX + self.shape.w * 0.35,
                16.,
                self.shape.w * 0.5,
                WHITE,
                0.29 * self.opacity * self.shape.opacity,
            );
            return;
        }
        if h.style.theme == Theme::Black {
            return;
        }
        c.glow(
            CX - 132.,
            14.,
            141.,
            self.accent(color),
            self.glow
                * if h.style.theme == Theme::Adaptive {
                    0.085
                } else {
                    0.22
                },
        );
        if h.style.theme == Theme::Glass {
            c.glow(CX + 93., 0., 244., LILAC, 0.14);
        }
    }
    pub(super) fn feedback(&self, c: &Canvas) {
        let style = &self.tools.hub.style;
        if !self.animate || style.lite {
            return;
        }
        if let Some((x, y, at)) = style.clicked {
            let u = (self.time - at) / 0.23;
            if (0. ..1.).contains(&u) {
                c.color(WHITE, 0.38 * (1. - u));
                c.ring(x, y, 3. + 19. * u, 1., 1.8);
            }
        }
        if self.mode == Mode::ChatBadge {
            c.glow(
                CX + 60.,
                19.,
                26.,
                MINT,
                0.26 + 0.14 * (self.time * 3.).cos(),
            );
        }
        if self.mode == Mode::Panel(Panel::Files) && style.added > 0. {
            let t = (self.time - style.added) / 0.38;
            if (0. ..1.).contains(&t) {
                c.glow(CX, 126. - 54. * t, 150. - 35. * t, AQUA, 0.32 * (1. - t));
            }
        }
    }
    pub(super) fn navigation(&self, c: &Canvas, panel: Panel) {
        if self.mist() || self.tools.hub.style.theme == Theme::Adaptive {
            self.island_navigation(c, panel);
            return;
        }
        let hub = &self.tools.hub;
        let foreground = WHITE;
        let open = hub.more_cursor.is_some();
        for (action, left, width) in hub.navigation() {
            let (label, selected, accent) = match action {
                Action::Select(p) => (p.tab_label(), !open && panel == p, tint(p)),
                Action::More if open => (tr("更多"), true, LILAC),
                Action::More if hub.overflow().contains(&panel) => {
                    (panel.tab_label(), true, tint(panel))
                }
                Action::More => (tr("更多"), false, DIM),
                _ => unreachable!(),
            };
            let accent = if self.shape.layout == Layout::Vinyl {
                AMBER
            } else {
                accent
            };
            let x = left + width / 2.;
            let hot = self.hot == Some(Hit::Tool(action));
            let accent = self.accent(accent);
            if selected || hot {
                c.color(
                    if selected { accent } else { foreground },
                    if selected { 0.14 } else { 0.08 },
                );
                c.pill(left + 3., 8., width - 6., 28.);
            }
            c.color(
                if selected { accent } else { foreground },
                if selected || hot { 1. } else { 0.72 },
            );
            let inset = if action == Action::More { 14. } else { 0. };
            c.centered(
                label,
                x - inset / 2.,
                21.5,
                width - 8. - inset,
                (if label.chars().count() >= 7 { 11. } else { 13. })
                    * self.hover_scale(Hit::Tool(action)),
                selected,
            );
            if action == Action::More {
                let mid = left + width - 15.;
                let dy = if open { -1.6 } else { 1.6 };
                unsafe {
                    cairo_set_line_width(c.0, 1.4);
                }
                c.stroke(&[
                    (mid - 3.5, 22. - dy),
                    (mid, 22. + dy),
                    (mid + 3.5, 22. - dy),
                ]);
            }
        }
        if hub.style.hover_panel {
            self.pin_button(c, PANEL_PIN_X, 22.);
        }
        self.settings_button(c);
    }

    pub(super) fn settings_button(&self, c: &Canvas) {
        let style = &self.tools.hub.style;
        let hot = self.hot == Some(Hit::Tool(Action::Settings))
            && style
                .light_point
                .is_some_and(|(x, y)| self.shape.panel_header_contains(x, y));
        let turn = if hot && self.motion_enabled() {
            let t = ((self.time - style.hover_at) * style.speed / 0.13).clamp(0., 1.);
            (1. - (1. - t).powi(3)) * PI / 8.
        } else {
            0.
        };
        unsafe {
            let cr = c.0;
            cairo_save(cr);
            cairo_translate(cr, PANEL_SETTINGS_X, 22.);
            if hot {
                c.color(WHITE, 0.12);
                c.pill(-14., -14., 28., 28.);
            }
            c.color(WHITE, if hot { 1. } else { 0.76 });
            cairo_rotate(cr, turn);
            cairo_new_path(cr);
            cairo_set_line_width(cr, 1.4);
            for tooth in 0..8 {
                let a = tooth as f64 * PI / 4.;
                cairo_arc(cr, 0., 0., 7.5, a - 0.13, a + 0.13);
                cairo_arc(cr, 0., 0., 5.8, a + 0.22, a + PI / 4. - 0.22);
            }
            cairo_close_path(cr);
            cairo_stroke(cr);
            c.ring(0., 0., 2.45, 1., 1.4);
            cairo_restore(cr);
        }
    }
    pub(super) fn more_menu(&self, c: &Canvas, current: Panel) {
        let hub = &self.tools.hub;
        for (i, (tab, x, y, height)) in hub.menu_items(current).enumerate() {
            let active = tab == current;
            let hot = self.hot == Some(Hit::Tool(Action::Select(tab)))
                || (hub.keyboard && hub.more_cursor == Some(i));
            if active || hot {
                c.color(tint(tab), if hot { 0.20 } else { 0.10 });
                c.round(x, y, 172., height, 10.);
                c.fill();
            }
            let cy = y + height / 2.;
            c.color(tint(tab), 1.);
            c.symbol(tab, x + 20., cy);
            c.color(
                if active { tint(tab) } else { WHITE },
                if hot || active { 1. } else { 0.87 },
            );
            c.text(tab.title(), x + 40., cy, 126., 13., active);
        }
    }
    pub(super) fn actions(&self, c: &Canvas, p: Panel) {
        let c = &Canvas(c.0, self.mist());
        let h = &self.tools.hub;
        let s = &self.tools.shelf;
        if p == Panel::Files && s.selected.is_empty() {
            if s.undo.is_empty() {
                c.color(self.panel_ink(AQUA).1, 0.9);
                c.centered(tr("点击多选，拖出复制"), CX, 193., 330., 12., false);
            } else {
                c.color(
                    AQUA,
                    if self.hot == Some(Hit::Tool(Action::Undo)) {
                        0.24
                    } else {
                        0.14
                    },
                );
                c.pill(CX - 60., 179., 120., 30.);
                c.color(self.panel_ink(AQUA).2, 1.);
                c.centered(tr("撤销"), CX, 193.5, 114., 12., true);
            }
            return;
        }
        let count = h.action_count(p);
        let width = 348. / count as f64;
        for (i, mut label) in h.labels(p).into_iter().take(count).enumerate() {
            let mut enabled = true;
            let a = if p == Panel::Music && i >= 2 && h.media.entries.len() > 3 {
                let prev = i == 2;
                label = if prev { "‹" } else { "›" };
                enabled = if prev {
                    h.media.page > 0
                } else {
                    (h.media.page + 1) * 3 < h.media.entries.len()
                };
                if prev { Action::Prev } else { Action::Next }
            } else if p == Panel::Files {
                enabled = if i == 3 {
                    !s.undo.is_empty()
                } else {
                    !s.selected.is_empty()
                };
                if i == 0 && enabled && s.selected.iter().all(|f| s.pinned.contains(f)) {
                    label = tr("取消固定");
                }
                [Action::Pin, Action::Preview, Action::CopyPath, Action::Undo][i]
            } else {
                if p == Panel::Weather && i == 0 {
                    enabled = !matches!(h.weather.status, crate::weather::Status::Loading);
                }
                if p == Panel::Agenda && i == 0 && h.deadline > 0 {
                    label = tr("取消提醒");
                }
                if p == Panel::Music {
                    enabled = self.track.is_some_and(|t| t.supports(i));
                    if let Some(t) = self.track {
                        if i == 0 && t.shuffle == Some(true) {
                            label = tr("顺序");
                        }
                        if i == 1 {
                            label = match t.repeat.as_str() {
                                "Track" => tr("单曲循环"),
                                "Playlist" => tr("列表循环"),
                                _ => tr("循环"),
                            };
                        }
                    }
                } else if i > 1 && !matches!(p, Panel::Focus | Panel::Weather) {
                    enabled = h.feed(p).is_some_and(|f| {
                        if i == 2 {
                            f.page != 0
                        } else {
                            h.rows(p).len() > 3 * (f.page + 1)
                        }
                    });
                }
                Action::Button(i)
            };
            let active = self.hot == Some(Hit::Tool(a))
                || (h.keyboard && matches!(p, Panel::Focus | Panel::Weather) && h.cursor == i);
            let x = 82. + width * i as f64;
            let center = x + width / 2.;
            unsafe {
                cairo_save(c.0);
            }
            if self.animate && !h.style.lite {
                if enabled && active {
                    let k = self.hover_scale(Hit::Tool(a));
                    unsafe {
                        cairo_translate(c.0, center, 194.);
                        cairo_scale(c.0, k, k);
                        cairo_translate(c.0, -center, -194.);
                    }
                }
                if let Some((px, py, at)) = h
                    .style
                    .clicked
                    .and_then(|(x, y, t)| self.shape.panel_coords(x, y).map(|(px, py)| (px, py, t)))
                {
                    let t = (self.time - at) / 0.16;
                    if (x..x + width).contains(&px) && py > 174. && (0. ..1.).contains(&t) {
                        let k = 1. - 0.09 * (t * PI).sin();
                        unsafe {
                            cairo_translate(c.0, center, 194.);
                            cairo_scale(c.0, k, k);
                            cairo_translate(c.0, -center, -194.);
                        }
                    }
                }
            }
            let primary =
                if p == Panel::Files && matches!(h.style.theme, Theme::Mist | Theme::Adaptive) {
                    enabled && i == 2
                } else if p == Panel::Music {
                    self.track.is_some_and(|t| match i {
                        0 => t.shuffle == Some(true),
                        1 => matches!(t.repeat.as_str(), "Playlist" | "Track"),
                        _ => false,
                    })
                } else {
                    i == 0 && enabled
                };
            let foreground = WHITE;
            let accent = if self.shape.layout == Layout::Vinyl {
                AMBER
            } else if p == Panel::Focus && h.style.theme == Theme::Adaptive {
                super::player::JADE
            } else {
                tint(p)
            };
            let accent = if p == Panel::Files && h.style.theme == Theme::Adaptive {
                if matches!(self.shape.layout, Layout::Pair(_)) {
                    material::LAVENDER
                } else {
                    player::JADE
                }
            } else {
                self.accent(accent)
            };
            if p == Panel::Files && matches!(h.style.theme, Theme::Adaptive | Theme::Mist) {
                let raw = Canvas(c.0, false);
                let bg = if self.mist() {
                    material::PURPLE
                } else {
                    accent
                };
                raw.color(
                    if primary { bg } else { WHITE },
                    if primary {
                        if active { 0.85 } else { 1. }
                    } else if self.mist() {
                        if active { 1. } else { 0.69 }
                    } else if active {
                        0.20
                    } else {
                        0.095
                    },
                );
                raw.pill(x + 3., 179., width - 6., 30.);
                raw.color(
                    match (self.mist(), primary) {
                        (true, true) | (false, false) => WHITE,
                        (false, true) => material::INK,
                        (true, false) => material::PURPLE,
                    },
                    if enabled { 1. } else { 0.42 },
                );
                raw.centered(label, center, 193.5, width - 10., 11.5, true);
                unsafe {
                    cairo_restore(c.0);
                }
                continue;
            }
            c.color(
                if primary { accent } else { foreground },
                if active {
                    0.26
                } else if primary {
                    0.16
                } else {
                    0.075
                },
            );
            if self.shape.layout == Layout::Vinyl {
                c.key_cap(x + 4., 179., width - 8., 29., primary);
            } else {
                c.pill(x + 3., 179., width - 6., 30.);
            }
            c.color(
                if primary && self.shape.layout == Layout::Vinyl {
                    (0.12, 0.09, 0.065)
                } else if primary {
                    accent
                } else {
                    foreground
                },
                if enabled { 1. } else { 0.38 },
            );
            c.centered(
                label,
                center,
                193.5,
                width - 9.,
                if matches!(label, "‹" | "›") {
                    18.
                } else {
                    11.6
                },
                primary,
            );
            unsafe {
                cairo_restore(c.0);
            }
        }
    }
    pub(super) fn music_sources(&self, c: &Canvas) {
        let h = &self.tools.hub;
        let accent = self.accent(super::player::JADE);
        let hot = self.hot == Some(Hit::Tool(Action::Source(0)));
        if h.manual_source {
            c.color(accent, if hot { 0.24 } else { 0.10 });
            c.pill(82., 43., 151., 24.);
        }
        let left = if !h.flash.is_empty() {
            h.flash.clone()
        } else if h.manual_source {
            format!("{}  ×", h.source_name)
        } else {
            tr("自动选择").to_owned()
        };
        c.color(if hot { WHITE } else { accent }, 1.);
        c.text(&left, 91., 55., 139., 12., true);
        if let Some(t) = self.track.filter(|t| t.volume.is_some()) {
            self.volume_bar(c, VolumeBar::PANEL, t, true);
        } else if !h.media.entries.is_empty() {
            c.color(DIM, 1.);
            c.label(tr("不支持调节音量"), (235., 55., 189.), 11., false, 2);
        }
        if h.media.entries.is_empty() {
            c.color(accent, 1.);
            c.symbol(Panel::Music, CX, 99.);
            c.color(DIM, 1.);
            c.centered(tr("等待播放器"), CX, 127., 325., 13., false);
        }
        for i in 0..3 {
            let Some(row) = h.row(Panel::Music, i) else {
                break;
            };
            let y = 70. + 34. * i as f64;
            let current = self.track.filter(|t| t.owner == row.id);
            let hot = self.hot == Some(Hit::Tool(Action::Row(i))) || h.keyboard && h.cursor == i;
            let color = if current.is_some() { accent } else { WHITE };
            c.color(
                color,
                if hot {
                    0.22
                } else if current.is_some() {
                    0.14
                } else {
                    0.065
                },
            );
            c.fill_box(83., y, 346., 31., 10.);
            c.color(color, if current.is_some() { 1. } else { 0.55 });
            if let Some(t) = current {
                c.waveform(92., y + 15., 0., t.playing);
            } else {
                c.symbol(Panel::Music, 103., y + 15.);
            }
            c.color(WHITE, 1.);
            c.text(&row.title, 123., y + 15., 160., 12.5, true);
            c.color(if current.is_some() { accent } else { DIM }, 1.);
            c.label(&row.sub, (287., y + 15., 105.), 11., true, 2);
            c.color(
                if row.starred { AMBER } else { WHITE },
                if row.starred || self.hot == Some(Hit::Tool(Action::Star(i))) {
                    1.
                } else {
                    0.6
                },
            );
            c.centered(
                if row.starred { "★" } else { "☆" },
                412.,
                y + 14.,
                23.,
                16.,
                true,
            );
        }
        self.actions(c, Panel::Music);
    }

    pub(super) fn workspace(&self, c: &Canvas, p: Panel) {
        let h = &self.tools.hub;
        let f = &h.focus;
        let color = tint(p);
        if p == Panel::Weather {
            self.weather_panel(c);
        } else if p == Panel::Focus && self.shape.layout == Layout::Vinyl {
            self.vinyl_focus(c);
        } else if p == Panel::Focus && self.tools.hub.style.theme == Theme::Adaptive {
            self.quiet_focus(c);
        } else if p == Panel::Focus {
            let color = if f.on_break { MINT } else { AMBER };
            c.glow(146., 105., 130., color, 0.14 * self.glow);
            c.color(color, 0.18);
            c.ring(151., 107., 50., 1., 6.);
            c.color(color, 1.);
            c.ring(
                151.,
                107.,
                50.,
                f.seconds as f64 / f.duration().max(1) as f64,
                6.,
            );
            c.color(WHITE, 1.);
            c.centered(&hub::clock(f.seconds), 151., 106., 93., 21., true);
            c.color(color, 1.);
            c.text(
                if f.on_break {
                    tr("休息")
                } else {
                    tr("专注计时")
                },
                235.,
                73.,
                189.,
                15.,
                true,
            );
            c.color(WHITE, 1.);
            c.text(
                &format!("{} min", f.total / 60),
                234.,
                108.,
                182.,
                24.,
                true,
            );
            c.color(DIM, 1.);
            c.text(tr("今日专注"), 235., 140., 182., 12., false);
        } else {
            let title = if p == Panel::Clipboard && h.editing {
                format!("⌕  {}│", h.query)
            } else {
                p.title().into()
            };
            c.color(color, 1.);
            c.text(&title, 89., 54., 181., 13., true);
            let note = match p {
                Panel::Agenda if h.deadline > 0 => hub::clock(h.deadline.saturating_sub(h.at)),
                _ => h
                    .feed(p)
                    .filter(|_| h.has_pages(p))
                    .map_or(String::new(), |f| {
                        format!("{} / {}", f.page + 1, h.rows(p).len().div_ceil(3))
                    }),
            };
            c.color(DIM, 1.);
            c.label(&note, (261., 54., 160.), 11., false, 2);
            if h.rows(p).is_empty() {
                let msg = match p {
                    Panel::Clipboard if !h.clip_enabled => tr("请在设置中开启剪贴板"),
                    Panel::Devices => tr("没有可用的设备"),
                    Panel::Agenda if !h.calendar => tr("请在设置中开启日程"),
                    Panel::Transfers if !h.progress => tr("请在设置中开启传输"),
                    _ => tr("暂无数据"),
                };
                c.color(DIM, 1.);
                c.centered(msg, CX, 118., 333., 13., false);
            }
            for i in 0..3 {
                let Some(row) = h.row(p, i) else {
                    break;
                };
                let y = 70. + 34. * i as f64;
                let hot =
                    self.hot == Some(Hit::Tool(Action::Row(i))) || h.keyboard && h.cursor == i;
                c.color(WHITE, if hot { 0.155 } else { 0.066 });
                c.round(83., y, 346., 31., 9.);
                c.fill();
                let pic = if p == Panel::Clipboard {
                    h.images.get(&row.id)
                } else {
                    None
                };
                if let Some(pic) = pic {
                    c.picture(Some(pic), 89., y + 2., 27., Picture::Music);
                }
                let x = if pic.is_some() { 123. } else { 94. };
                c.color(WHITE, 1.);
                c.text(&row.title, x, y + 15., 289. - x, 12.3, true);
                let sub = match p {
                    Panel::Agenda => {
                        if row.at > h.at {
                            format!("{} min", (row.at - h.at).div_ceil(60))
                        } else {
                            tr("现在").into()
                        }
                    }
                    Panel::Clipboard => format!("{}m", h.at.saturating_sub(row.at) / 60),
                    Panel::Transfers => row
                        .progress
                        .map_or(row.sub.clone(), |v| format!("{:.0}%", v * 100.)),
                    _ => row.sub.clone(),
                };
                c.color(DIM, 1.);
                c.label(&sub, (291., y + 15., 104.), 10.8, false, 2);
                let side = match p {
                    Panel::Clipboard => {
                        if row.starred {
                            "★"
                        } else {
                            "☆"
                        }
                    }
                    Panel::Devices if row.id.starts_with("bt:") => "×",
                    Panel::Agenda if row.id.starts_with("todo:") => "✓",
                    _ => "›",
                };
                c.color(color, 1.);
                c.centered(side, 412., y + 14., 23., 16., true);
                if let Some(v) = row.progress {
                    c.pill(92., y + 28., 321. * v, 2.);
                }
            }
        }
        self.actions(c, p);
    }
    pub(super) fn live(&self, c: &Canvas, p: Panel) {
        let h = &self.tools.hub;
        let is_toast = matches!(self.mode, Mode::Toast(_));
        if p == Panel::Dashboard && !is_toast {
            self.dashboard_compact(&Canvas(c.0, false));
            return;
        }
        if p == Panel::Weather && !is_toast {
            self.weather_compact(c);
            return;
        }
        let x = if is_toast { 119. } else { 145. };
        c.color(tint(p), 1.);
        if is_toast && matches!(p, Panel::Transfers | Panel::Focus | Panel::Agenda) {
            let t = h
                .toast
                .as_ref()
                .map_or(1., |v| (4. - (v.3 - self.time)) / 0.25);
            let t = if self.animate && !h.style.lite {
                t.clamp(0., 1.)
            } else {
                1.
            };
            c.ring(x, 34., 13., t, 2.);
            if t > 0.5 {
                c.stroke(&[(x - 6., 34.), (x - 1., 39.), (x + 7., 29.)]);
            }
        } else {
            c.symbol(p, x, if is_toast { 34. } else { 20. });
        }
        if let Some((title, body, _, _)) = h.toast.as_ref().filter(|_| is_toast) {
            c.color(WHITE, 1.);
            c.text(title, x + 24., 20., 260., 14., true);
            c.color(DIM, 1.);
            c.text(body, x + 24., 44., 260., 12., false);
            return;
        }
        let (title, value) = match p {
            Panel::Focus => (
                if h.focus.on_break {
                    tr("休息")
                } else {
                    tr("专注计时")
                },
                hub::clock(h.focus.seconds),
            ),
            Panel::Agenda => h
                .agenda
                .entries
                .iter()
                .find(|e| e.at >= h.at)
                .map_or((p.title(), String::new()), |r| {
                    (&*r.title, format!("{} min", (r.at - h.at).div_ceil(60)))
                }),
            _ => h
                .transfers
                .entries
                .iter()
                .find(|e| e.progress != Some(1.))
                .map_or((p.title(), String::new()), |r| {
                    (
                        &*r.title,
                        r.progress
                            .map_or(r.sub.clone(), |v| format!("{:.0}%", v * 100.)),
                    )
                }),
        };
        c.color(WHITE, 1.);
        c.text(title, x + 19., 20., 141., 13., true);
        c.color(tint(p), 1.);
        c.label(&value, (303., 20., 70.), 12., true, 2);
    }
}
