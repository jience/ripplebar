use super::*;
use crate::{
    tools::Action,
    usage::{NAMES, Record, Unit},
};

const PALETTE: [Rgb; 4] = [
    (1., 0.54, 0.37),
    (0.38, 0.90, 0.72),
    (0.72, 0.61, 1.),
    (0.36, 0.68, 1.),
];

fn percentage(r: Option<Record>) -> String {
    r.map_or_else(
        || "—".into(),
        |r| {
            if r.balance() {
                return r.numbers();
            }
            let p = r.percent();
            if p >= 1000. {
                ">999%".into()
            } else {
                format!("{:.0}%", p.floor())
            }
        },
    )
}
impl Canvas {
    fn meter(&self, x: f64, y: f64, radius: f64, i: usize, record: Option<Record>) {
        let pct = record.map_or(0., |r| r.percent() / 100.);
        unsafe {
            cairo_save(self.0);
            cairo_set_line_cap(self.0, 1);
            cairo_set_line_width(self.0, radius * 0.155);
            for (fraction, alpha) in [(1., 0.2), (pct.min(1.), 1.)] {
                if fraction <= 0. {
                    continue;
                }
                self.color(PALETTE[i], alpha);
                cairo_new_path(self.0);
                cairo_arc(self.0, x, y, radius, -FRAC_PI_2, PI * (2. * fraction - 0.5));
                cairo_stroke(self.0);
            }
            cairo_restore(self.0);
        }
        self.color(WHITE, 1.);
        self.centered(
            &percentage(record),
            x,
            y,
            radius * 1.96,
            if radius > 30. { 17. } else { 11. },
            true,
        );
    }

    // Draw the service marks as paths so the island works offline at every scale.
    fn mark(&self, x: f64, y: f64, size: f64, i: usize) {
        let cr = self.0;
        unsafe {
            cairo_save(cr);
            cairo_translate(cr, x, y);
            cairo_scale(cr, size / 24., size / 24.);
            self.color(PALETTE[i], 1.);
            match i {
                0 => {
                    for j in 0..12 {
                        let h = if j % 2 == 0 { 11.8 } else { 10.8 };
                        cairo_rotate(cr, PI / 6.);
                        self.polygon(&[
                            (-1., 1.),
                            (-1.7, -h + 1.),
                            (-1.2, -h),
                            (1., -h),
                            (1.4, -h + 1.),
                            (1., 1.),
                        ]);
                    }
                }
                1 => {
                    for _ in 0..6 {
                        cairo_new_path(cr);
                        cairo_move_to(cr, -3.28, 1.89);
                        cairo_line_to(cr, -3.28, -5.14);
                        cairo_curve_to(cr, -3.28, -11.1, 4.75, -12.9, 7.32, -7.61);
                        cairo_set_line_width(cr, 1.55);
                        cairo_set_line_cap(cr, 1);
                        cairo_stroke(cr);
                        cairo_rotate(cr, PI / 3.);
                    }
                }
                2 => {
                    cairo_new_path(cr);
                    cairo_move_to(cr, 0., -12.);
                    for _ in 0..4 {
                        cairo_curve_to(cr, 1.3, -5.3, 5.3, -1.3, 12., 0.);
                        cairo_rotate(cr, FRAC_PI_2);
                    }
                    self.fill();
                }
                _ => {
                    cairo_new_path(cr);
                    cairo_move_to(cr, -12., 0.);
                    cairo_curve_to(cr, -9., 4.2, -3., 3.6, -4.6, 1.);
                    cairo_curve_to(cr, -6.6, -4.5, -2., -7.2, 2.7, -3.7);
                    cairo_curve_to(cr, 5., -2., 6.5, -1.1, 8., -2.5);
                    cairo_curve_to(cr, 6.6, -4., 6.6, -6.7, 7.9, -8.);
                    cairo_curve_to(cr, 9.3, -7.6, 10., -6.6, 10.4, -5.9);
                    cairo_curve_to(cr, 11., -6.45, 12.3, -6.7, 13.4, -6.);
                    cairo_curve_to(cr, 13.4, -4., 12., -2., 10.2, -1.9);
                    cairo_curve_to(cr, 7.6, 10.9, -7.3, 12.5, -12., 0.);
                    self.fill();
                    self.color((0., 0., 0.), 1.);
                    self.pill(-3.2, -2.6, 1.7, 1.7);
                    cairo_new_path(cr);
                    cairo_move_to(cr, -0.5, -2.3);
                    cairo_curve_to(cr, 1., -2.5, 2.7, 0.6, 5.1, 0.9);
                    cairo_curve_to(cr, 2.2, 2.6, 1.5, -1.3, -0.5, -2.3);
                    self.fill();
                }
            }
            cairo_restore(cr);
        }
    }
}
impl View<'_> {
    pub(super) fn usage_overview(&self, c: &Canvas) {
        let u = &self.tools.usage;
        let (text, dim, accent) = self.panel_ink(PALETTE[2]);
        let analog = self.shape.layout == Layout::Vinyl;
        if !u.configured() && u.visible().next().is_some() {
            let n = u.visible().count() as f64;
            for (slot, i) in u.visible().enumerate() {
                c.mark(CX + (slot as f64 - (n - 1.) / 2.) * 49., 82., 28., i);
            }
            c.color(text, 1.);
            c.centered(tr("连接用量来源"), CX, 124., 330., 16., true);
            c.color(dim, 1.);
            c.centered(
                tr("在设置的 AI 页中开启自动获取"),
                CX,
                149.,
                360.,
                12.,
                false,
            );
            c.color(accent, 0.22);
            c.pill(CX - 68., 171., 136., 32.);
            c.color(text, 1.);
            c.centered(tr("设置"), CX, 186., 132., 13., true);
            return;
        }
        if u.visible().next().is_none() {
            c.color(dim, 1.);
            c.centered(tr("在设置的 AI 页中启用服务"), CX, 126., 350., 14., false);
        }
        if let Some(slot) = u.setup_slot() {
            let (x, y, w, h) = u.rect(slot);
            let hot = self.hot == Some(Hit::Tool(Action::Settings));
            c.color(accent, if hot { 0.16 } else { 0.065 });
            c.fill_box(x, y + 3., w, h - 6., 13.);
            c.color(accent, 1.);
            c.centered(
                tr("＋ 接入更多服务"),
                x + w / 2.,
                y + h / 2.,
                w - 14.,
                12.,
                true,
            );
        }
        for (slot, i) in u.visible().enumerate() {
            let (x, y, w, h) = u.rect(slot);
            let highlight = self.hot == Some(Hit::Tool(Action::Select(Panel::Detail(i))))
                || self.tools.hub.keyboard && self.tools.hub.cursor == slot;
            let rec = u.valid(i).map(|r| r.overview(self.tools.hub.remaining));
            let label = rec.map_or_else(
                || {
                    tr(if u.failed[i] {
                        "同步失败"
                    } else if u.records[i].is_some() {
                        "记录已过期"
                    } else if u.services[i].auto {
                        "等待同步"
                    } else {
                        "暂无数据"
                    })
                    .to_owned()
                },
                |r| {
                    if self.tools.hub.remaining && !r.balance() {
                        tr("剩余").to_owned()
                    } else {
                        r.caption(i)
                    }
                },
            );
            let status = if u.failed[i] {
                AMBER
            } else if rec.is_some() {
                if self.light_panel() {
                    (0.08, 0.49, 0.34)
                } else {
                    PALETTE[1]
                }
            } else {
                dim
            };
            let age = rec.filter(|r| r.updated != 0).map(|r| {
                let minutes = u.at.saturating_sub(r.updated) / 60;
                if minutes == 0 {
                    tr("刚刚").to_owned()
                } else if minutes < 60 {
                    format!("{minutes}m")
                } else {
                    format!("{}h", minutes / 60)
                }
            });
            let color = if rec.is_none() {
                dim
            } else if self.light_panel() || analog {
                accent
            } else {
                PALETTE[i]
            };
            if u.list {
                let mid = y + h / 2.;
                if highlight {
                    c.color(text, 0.075);
                    c.round(x, y, w, h, 12.);
                    c.fill();
                }
                c.mark(x + 17., mid, 23., i);
                c.color(text, 1.);
                c.text(NAMES[i], x + 40., mid - 8., 148., 14., true);
                if u.services[i].auto {
                    c.color(status, 1.);
                    c.pill(x + 119., mid - 11., 6., 6.);
                    if let Some(age) = &age {
                        c.text(age, x + 130., mid - 8., 52., 10., false);
                    }
                }
                let caption = match rec {
                    Some(r) if r.weekly.is_some() => dual_caption(r, self.tools.hub.remaining),
                    Some(r) if r.balance() || r.unit == Unit::Context => label,
                    Some(r) if matches!(r.unit, Unit::Weekly | Unit::Session | Unit::Spend) => {
                        format!("{} · {}", label, r.countdown(u.at))
                    }
                    Some(r) if self.tools.hub.remaining => {
                        format!("{} · {}", label, r.amount(r.used))
                    }
                    Some(r) if r.unit != Unit::Manual => r.numbers(),
                    _ => label,
                };
                c.color(dim, 1.);
                c.text(&caption, x + 40., mid + 9., 145., 11.5, false);
                if let Some(r) = rec.filter(|r| r.balance()) {
                    c.color(color, 1.);
                    c.label(&r.numbers(), (244., mid, 178.), 15., true, 2);
                    continue;
                }
                if analog {
                    let f = rec.map_or(0., |r| r.percent() / 100.);
                    for k in 0..20 {
                        c.color(AMBER, if (k as f64) < f * 20. { 1. } else { 0.18 });
                        c.fill_box(268. + 4.9 * k as f64, mid - 7., 3., 14., 0.8);
                    }
                } else {
                    c.color(text, 0.14);
                    c.pill(268., mid - 2.5, 98., 5.);
                    if let Some(r) = rec {
                        c.color(color, 1.);
                        c.pill(268., mid - 2.5, 98. * (r.percent() / 100.).min(1.), 5.);
                    }
                }
                c.color(color, 1.);
                c.centered(&percentage(rec), 397., mid, 61., 13., true);
            } else {
                c.color(text, if highlight { 0.135 } else { 0.069 });
                c.round(x, y, w, h, 16.);
                c.fill();
                c.glow(x + 23., y + 23., 56., color, self.glow * 0.16);
                c.mark(x + 21., y + 26., 19., i);
                c.color(text, 1.);
                let auto = u.services[i].auto;
                c.text(
                    NAMES[i],
                    x + 35.,
                    y + if auto { 19. } else { 26. },
                    79.,
                    13.,
                    true,
                );
                if auto {
                    c.color(status, 1.);
                    c.pill(x + 36., y + 32., 5., 5.);
                    c.color(dim, 1.);
                    let state = if u.failed[i] {
                        tr("同步失败")
                    } else {
                        age.as_deref().unwrap_or(tr("等待同步"))
                    };
                    c.text(state, x + 45., y + 34., 66., 9.5, false);
                }
                c.color(dim, 1.);
                let label_width = if rec.is_some_and(Record::balance) {
                    70.
                } else {
                    101.
                };
                let label = match rec {
                    Some(r) if r.weekly.is_some() => dual_caption(r, self.tools.hub.remaining),
                    None if auto => tr("查看接入说明").into(),
                    _ => label,
                };
                c.text(
                    &label,
                    x + 13.,
                    y + if auto { 57. } else { 53. },
                    label_width,
                    11.,
                    false,
                );
                if let Some(r) = rec.filter(|r| r.balance()) {
                    c.color(color, 1.);
                    c.label(&r.numbers(), (x + 84., y + 52., 77.), 14., true, 2);
                } else if self.light_panel() {
                    c.color(accent, 0.16);
                    c.ring(x + 139., y + 38., 22., 1., 3.4);
                    c.color(accent, 1.);
                    c.ring(
                        x + 139.,
                        y + 38.,
                        22.,
                        rec.map_or(0., |r| (r.percent() / 100.).min(1.)),
                        3.4,
                    );
                    c.color(text, 1.);
                    c.centered(&percentage(rec), x + 139., y + 38., 44., 11., true);
                } else {
                    c.meter(x + 139., y + 38., 22., i, rec);
                }
            }
        }
    }
    pub(super) fn usage_detail(&self, c: &Canvas, i: usize) {
        let u = &self.tools.usage;
        c.glow(132., 62., 162., PALETTE[i], self.glow * 0.29);
        for (x, s) in [(91., "‹"), (421., "×")] {
            c.color(WHITE, 0.09);
            c.pill(x - 13., 9., 26., 26.);
            c.color(DIM, 1.);
            c.centered(s, x, 20., 24., 18., false);
        }
        c.mark(122., 22., 21., i);
        c.color(WHITE, 1.);
        let name = if i == 1
            && u.records[i].is_some_and(|r| matches!(r.unit, Unit::Session | Unit::Weekly))
        {
            "ChatGPT · Codex"
        } else {
            NAMES[i]
        };
        c.text(name, 139., 22., 129., 14., true);
        let Some(r) = u.valid(i) else {
            c.centered(
                tr(if u.failed[i] {
                    "同步失败"
                } else if u.records[i].is_some() {
                    "记录已过期"
                } else if u.services[i].auto {
                    "等待同步"
                } else {
                    "暂无数据"
                }),
                CX,
                109.,
                330.,
                16.,
                true,
            );
            c.color(DIM, 1.);
            c.centered(
                tr(if !u.services[i].auto {
                    "在设置的 AI 页中开启自动获取"
                } else if i == 0 || i == 2 {
                    "重启 CLI 后发送一条消息"
                } else {
                    "在设置的 AI 页中检查连接"
                }),
                CX,
                141.,
                356.,
                12.,
                false,
            );
            return;
        };
        let source = match r.unit {
            Unit::Manual => tr("手动记录").into(),
            _ if u.failed[i] => tr("上次同步失败").into(),
            _ => {
                let ago = u.at.saturating_sub(r.updated) / 60;
                if ago == 0 {
                    tr("刚刚").into()
                } else {
                    format!("{} {}", ago, tr("分钟前"))
                }
            }
        };
        c.color(DIM, 1.);
        c.label(&source, (271., 22., 121.), 11.5, false, 2);
        if let Some((week, reset)) = r.weekly {
            for (row, label, percent, deadline) in [
                (0., tr("五小时额度"), r.used, r.reset),
                (1., tr("每周额度"), week, reset),
            ] {
                let y = 56. + 46. * row;
                c.color(WHITE, 1.);
                c.text(label, 92., y, 135., 12.5, true);
                c.color(DIM, 1.);
                c.label(
                    &Record::until(deadline, u.at),
                    (219., y, 131.),
                    11.5,
                    false,
                    2,
                );
                c.color(PALETTE[i], 1.);
                c.label(&format!("{percent:.0}%"), (354., y, 61.), 14., true, 2);
                c.color(WHITE, 0.13);
                c.pill(92., y + 14., 323., 5.);
                if percent > 0. {
                    c.color(PALETTE[i], 1.);
                    c.pill(92., y + 14., (3.23 * percent).max(5.), 5.);
                }
            }
        } else {
            if r.balance() {
                c.mark(131., 94., 56., i);
            } else {
                c.meter(131., 94., 38., i, Some(r));
            }
            c.color(DIM, 1.);
            c.text(&r.caption(i), 198., 65., 225., 12., false);
            c.color(WHITE, 1.);
            c.text(&r.numbers(), 197., 91., 233., 18., true);
            c.color(PALETTE[i], 1.);
            let info = if r.balance() {
                tr("可用余额").to_owned()
            } else if !r.has_period() {
                format!("{} {}", tr("已用"), percentage(Some(r)))
            } else {
                format!("{} {}", tr("重置倒计时"), r.countdown(u.at))
            };
            c.text(&info, 198., 119., 228., 12., false);
        }
        c.color(WHITE, 0.065);
        c.round(80., 147., 352., 61., 14.);
        c.fill();
        c.color(DIM, 1.);
        let days = self.tools.hub.view_days;
        let history = &r.history[30 - days..];
        c.text(
            &format!("{} ⇄", tr(if days == 7 { "近 7 天" } else { "近 30 天" })),
            95.,
            166.,
            124.,
            11.8,
            false,
        );
        let peak = history.iter().flatten().copied().fold(0., f64::max);
        if history.iter().all(Option::is_none) {
            c.text(tr("无历史记录"), 95., 187., 315., 12., false);
            return;
        }
        let total = history.iter().flatten().sum();
        let legend = match r.unit {
            Unit::Session | Unit::Weekly | Unit::Context | Unit::Spend => {
                format!("{} {:.0}%", tr("峰值"), peak)
            }
            Unit::BalanceCny | Unit::BalanceUsd => format!("{} {}", tr("峰值"), r.amount(peak)),
            Unit::Turns => format!("{} {}", r.amount(total), tr("轮")),
            Unit::Requests => format!("{} {}", r.amount(total), tr("次请求")),
            _ => r.amount(total),
        };
        c.color(WHITE, 1.);
        c.text(&legend, 95., 187., 128., 13., true);
        for (j, point) in history.iter().enumerate() {
            let x = 231. + 189. / days as f64 * j as f64;
            let h = point.map_or(2., |n| (28. * n / peak.max(0.000001)).max(2.));
            c.color(
                PALETTE[i],
                if point.is_none() {
                    0.15
                } else if j == days - 1 {
                    1.
                } else {
                    0.55
                },
            );
            c.round(x, 184. - h, if days == 7 { 16. } else { 4. }, h, 3.);
            c.fill();
            c.color(DIM, 1.);
            if days > 7 && j != days - 1 && j % 7 != 0 {
                continue;
            }
            let day = if j == days - 1 {
                tr("今天").into()
            } else {
                format!("−{}d", days - 1 - j)
            };
            c.centered(&day, x + 8., 195., 29., 9., false);
        }
    }
    pub(super) fn usage_compact(&self, c: &Canvas) {
        let u = &self.tools.usage;
        if let Mode::AiAlert(i) = self.mode {
            c.glow(117., 28., 90., PALETTE[i], self.glow * 0.42);
            c.mark(118., 34., 35., i);
            c.color(WHITE, 1.);
            c.text(NAMES[i], 148., 22., 190., 15., true);
            c.color(DIM, 1.);
            if let Some(r) = u.valid(i) {
                if r.balance() {
                    c.color(AMBER, 1.);
                    c.text(tr("余额偏低"), 148., 46., 140., 12., true);
                    c.label(&r.numbers(), (270., 34., 136.), 17., true, 2);
                    return;
                }
                let subtitle = if matches!(r.unit, Unit::Cny | Unit::Usd) {
                    let key = if r.limit >= r.used {
                        "剩余"
                    } else {
                        "已超出"
                    };
                    format!(
                        "{} · {} {}",
                        r.label(),
                        tr(key),
                        r.amount((r.limit - r.used).abs())
                    )
                } else {
                    format!("{} · {}", r.caption(i), r.numbers())
                };
                c.text(&subtitle, 148., 46., 202., 12., false);
            }
            c.meter(385., 34., 22., i, u.valid(i));
        } else {
            let mut x = CX - u.visible().count() as f64 * 37. + 16.;
            for i in u.visible() {
                c.mark(x, 20., 20., i);
                c.color(WHITE, 1.);
                let shown = u.valid(i).map(|r| r.overview(self.tools.hub.remaining));
                c.text(&percentage(shown), x + 14., 20., 50., 12., true);
                x += 74.;
            }
        }
    }
}

fn dual_caption(r: Record, remaining: bool) -> String {
    let (week, _) = r.weekly.unwrap();
    if remaining {
        format!("{} 7d {week:.0}%", tr("剩余"))
    } else {
        format!("5h {:.0}% · 7d {week:.0}%", r.used)
    }
}
