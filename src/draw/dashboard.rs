//! A leading card and up to three supporting rows. A second group is available
//! when five or more sources have data. All bounds come from the input model.
use super::*;
use crate::hub::Entry;

fn color(panel: Panel) -> Rgb {
    match panel {
        Panel::Weather => weather::SKY,
        Panel::Focus => player::JADE,
        Panel::Agenda => (1., 0.74, 0.46),
        Panel::Transfers => (0.48, 0.90, 0.80),
        Panel::Usage => (0.77, 0.68, 1.),
        Panel::Files => (0.49, 0.76, 1.),
        _ => (0.48, 0.88, 0.96),
    }
}

impl View<'_> {
    pub(super) fn dashboard_panel(&self, c: &Canvas) {
        let h = &self.tools.hub;
        let board = self.tools.dashboard();
        let hot = |slot| {
            let target = board.action(slot).map(Hit::Tool);
            (target == self.hot
                && !h
                    .style
                    .light_point
                    .is_some_and(|(x, y)| self.shape.panel_header_contains(x, y)))
                || h.keyboard && h.cursor == slot
        };
        if board.panels.is_empty() {
            c.color(player::JADE, 0.9);
            c.symbol(Panel::Dashboard, CX, 74.);
            c.color(WHITE, 1.);
            c.centered(tr("暂无可用组件"), CX, 103., 327., 15., true);
            c.color(DIM, 1.);
            c.centered(tr("在功能设置中选择首页组件"), CX, 126., 337., 12., false);
            let (x, y, w, height) = board.rect(0);
            c.color(player::JADE, if hot(0) { 0.28 } else { 0.13 });
            c.pill(x, y, w, height);
            c.color(WHITE, 1.);
            c.centered(tr("设置"), CX, y + height / 2., w, 13., true);
            return;
        }
        for (i, &panel) in board.visible().iter().enumerate() {
            let (x, y, w, height) = board.rect(i);
            let m = self.tools.metric(panel);
            let mid = x + w / 2.;
            let cy = y + height / 2.;
            let accent = color(panel);
            let active = hot(i);
            if i == 0 || board.visible().len() == 2 {
                let mut ink = accent;
                if self.shape.layout == Layout::Vinyl {
                    ink = AMBER;
                }
                c.gradient(
                    (x, y),
                    (x + w, y + height),
                    &[
                        (0., ink, if active { 0.31 } else { 0.21 }),
                        (1., ink, if active { 0.15 } else { 0.06 }),
                    ],
                );
                c.fill_box(x, y, w, height, 18.);
                if panel == Panel::Monitor && board.visible().len() == 1 {
                    let sample = self.tools.monitor.last();
                    let memory = sample.memory.map(|(used, total)| used / total);
                    for (cx, title, tint, ratio) in [
                        (mid - 80., "CPU", ink, sample.cpu),
                        (mid + 80., tr("内存"), color(Panel::Usage), memory),
                    ] {
                        c.color(tint, 0.16);
                        c.ring(cx, cy, 49., 1., 6.);
                        c.color(tint, 1.);
                        c.ring(cx, cy, 49., ratio.unwrap_or_default(), 6.);
                        c.centered(title, cx, cy - 13., 82., 12., true);
                        c.color(WHITE, 1.);
                        let value =
                            ratio.map_or_else(|| "—".into(), |r| format!("{:.0}%", r * 100.));
                        c.centered(&value, cx, cy + 10., 82., 22., true);
                    }
                    continue;
                }
                c.color(ink, 1.);
                let value_y = cy + 10.;
                if let Some(r) = h
                    .weather
                    .report
                    .as_ref()
                    .filter(|_| panel == Panel::Weather)
                {
                    c.sky_icon(r.code, r.day, (mid, y + height * 0.23), 36.);
                } else {
                    c.symbol(panel, mid, y + height * 0.22);
                }
                c.color(WHITE, 1.);
                let size = match m.value.chars().count() {
                    0..=4 => 32.,
                    5..=6 => 26.,
                    _ => 18.,
                };
                c.centered(&m.value, mid, value_y, w - 14., size, true);
                c.color(ink, 1.);
                c.centered(&m.title, mid, value_y - 26., w - 16., 12., true);
                c.color(WHITE, 0.8);
                c.centered(&m.note, mid, value_y + 26., w - 14., 11., false);
                if let Some(frac) = m.percent {
                    c.color(ink, 0.2);
                    c.pill(mid - 44., y + height - 13., 88., 3.);
                    c.color(ink, 1.);
                    c.pill(mid - 44., y + height - 13., 88. * frac.clamp(0., 1.), 3.);
                }
            } else {
                c.color(
                    if active { accent } else { WHITE },
                    if active { 0.16 } else { 0.065 },
                );
                c.fill_box(x, y, w, height, 13.);
                c.color(accent, 1.);
                if let Some(r) = h
                    .weather
                    .report
                    .as_ref()
                    .filter(|_| panel == Panel::Weather)
                {
                    c.sky_icon(r.code, r.day, (x + 19., cy), 21.);
                } else {
                    c.symbol(panel, x + 19., cy);
                }
                c.color(WHITE, 0.96);
                c.text(&m.title, x + 36., cy - 8., w - 116., 12., true);
                c.color(accent, 1.);
                c.label(&m.value, (x + w - 81., cy - 8., 70.), 12., true, 2);
                c.color(DIM, 1.);
                c.text(&m.note, x + 36., cy + 8., w - 46., 10.5, false);
            }
        }
        if board.paged() {
            let (x, y, w, height) = board.rect(board.visible().len());
            let active = hot(board.visible().len());
            if active {
                c.color(WHITE, 0.09);
                c.pill(x, y, w, height);
            }
            for n in 0..2 {
                c.color(
                    if n == board.page { player::JADE } else { DIM },
                    if n == board.page { 1. } else { 0.55 },
                );
                c.pill(
                    x + 19. + n as f64 * 13.,
                    y + 13.,
                    if n == board.page { 10. } else { 5. },
                    5.,
                );
            }
            c.color(WHITE, if active { 1. } else { 0.73 });
            c.centered(tr("切换分组"), x + 80., y + 15., 78., 11., false);
        }
    }

    pub(super) fn dashboard_compact(&self, c: &Canvas) {
        let board = self.tools.dashboard();
        let count = board.panels.len().min(3);
        let width = 240. / count.max(1) as f64;
        for (i, &panel) in board.panels.iter().take(3).enumerate() {
            let value = self.tools.metric(panel).value;
            let x = CX - 120. + width * i as f64;
            let accent = color(panel);
            if i != 0 {
                c.color(WHITE, 0.14);
                c.pill(x, 13., 1., 15.);
            }
            let shift = if count == 1 { 45. } else { 0. };
            c.color(accent, 1.);
            c.symbol(panel, x + 15. + shift, 21.);
            c.color(WHITE, 1.);
            c.centered(&value, x + width / 2. + 10., 21., width - 27., 12., true);
        }
    }
}

pub(super) fn demo(tools: &mut Tools) {
    let h = &mut tools.hub;
    h.at = 40_080;
    h.calendar = true;
    h.agenda.entries = vec![Entry::new("sample", tr("设计评审"), "", h.at + 22 * 60)];
    h.focus.started = true;
    h.focus.running = true;
    h.focus.seconds = 1094;
    h.focus.total = 4320;
    weather::demo(h, false);
    h.progress = true;
    h.transfers.entries = vec![Entry {
        progress: Some(0.76),
        ..Entry::new("sample", "Coast.zip", "", h.at)
    }];
    tools.usage.records[1] = Some(crate::usage::Record::manual(42.));
    tools.shelf.paths = vec!["Trip.pdf".into(), "Album.zip".into()];
    tools.monitor.history.push_back(crate::monitor::Sample {
        cpu: Some(0.32),
        memory: Some((6.4, 16.)),
        rates: None,
    });
}
