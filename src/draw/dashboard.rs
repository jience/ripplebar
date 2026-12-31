//! All dashboard bounds, including the focus control, come from the input model.
use super::*;
use crate::dashboard::DashboardLayout;
use crate::hub::{Entry, Theme};
mod home;
mod landscape;
mod tiles;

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
        let companion = matches!(
            self.shape.layout,
            Layout::Pair(Pair::Tools(Panel::Dashboard, Side::Focus))
        );
        let board = self.tools.dashboard_for(companion);
        let (text, muted, tint) = if h.style.theme == Theme::Mist {
            (home::INK, home::MUTED, home::VIOLET)
        } else {
            (WHITE, DIM, player::JADE)
        };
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
            c.color(tint, 0.9);
            c.symbol(Panel::Dashboard, CX, 74.);
            c.color(text, 1.);
            c.centered(tr("暂无可用组件"), CX, 103., 327., 15., true);
            c.color(muted, 1.);
            c.centered(tr("在功能设置中选择首页组件"), CX, 126., 337., 12., false);
            let (x, y, w, height) = board.rect(0);
            c.color(tint, if hot(0) { 0.28 } else { 0.13 });
            c.pill(x, y, w, height);
            c.color(text, 1.);
            c.centered(tr("设置"), CX, y + height / 2., w, 13., true);
            return;
        }
        if board.layout != DashboardLayout::Auto {
            self.dashboard_tiles(c, &board, hot);
        } else if matches!(h.style.theme, Theme::Adaptive | Theme::Mist) {
            self.home_cards(c, &board, companion, hot);
        } else {
            self.classic_cards(c, &board, hot);
        }
        if board.paged() {
            let (x, y, w, height) = board.rect(board.visible().len());
            let active = hot(board.visible().len());
            if active {
                c.color(text, 0.09);
                c.pill(x, y, w, height);
            }
            for n in 0..2 {
                c.color(
                    if n == board.page { tint } else { muted },
                    if n == board.page { 1. } else { 0.55 },
                );
                c.pill(
                    x + 19. + n as f64 * 13.,
                    y + 13.,
                    if n == board.page { 10. } else { 5. },
                    5.,
                );
            }
            c.color(text, if active { 1. } else { 0.73 });
            c.centered(tr("切换分组"), x + 80., y + 15., 78., 11., false);
        }
    }

    fn classic_cards(
        &self,
        c: &Canvas,
        board: &crate::dashboard::Board,
        hot: impl Fn(usize) -> bool,
    ) {
        let h = &self.tools.hub;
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
    }

    pub(super) fn dashboard_compact(&self, c: &Canvas) {
        let panels = self.tools.dashboard_sources();
        let mist = self.tools.hub.style.theme == Theme::Mist;
        let text = if mist { home::INK } else { WHITE };
        let count = panels.len().min(3);
        let width = 240. / count.max(1) as f64;
        for (i, &panel) in panels.iter().take(3).enumerate() {
            let value = self.tools.metric(panel).value;
            let x = CX - 120. + width * i as f64;
            let accent = if mist { home::VIOLET } else { color(panel) };
            if i != 0 {
                c.color(text, 0.14);
                c.pill(x, 13., 1., 15.);
            }
            let shift = if count == 1 { 45. } else { 0. };
            c.color(accent, 1.);
            c.symbol(panel, x + 15. + shift, 21.);
            c.color(text, 1.);
            c.centered(&value, x + width / 2. + 10., 21., width - 27., 12., true);
        }
    }
}

pub(super) fn demo(tools: &mut Tools) {
    let h = &mut tools.hub;
    h.at = 40_080;
    h.calendar = true;
    h.agenda.entries = vec![Entry::new(
        "sample",
        &format!("11:30  {}", tr("设计评审")),
        "",
        h.at + 22 * 60,
    )];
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

#[test]
fn home_card_actions_match_the_preview_in_all_three_layouts() {
    use Panel::*;
    let mut tools = Tools::default();
    demo(&mut tools);
    for (theme, duet, first) in [
        (
            Theme::Adaptive,
            false,
            &[Focus, Weather, Agenda, Transfers][..],
        ),
        (Theme::Mist, true, &[Weather, Focus, Agenda, Transfers]),
        (Theme::Adaptive, true, &[Agenda, Weather, Transfers]),
    ] {
        tools.hub.style.theme = theme;
        tools.hub.style.duet = duet;
        tools.sync_dashboard_sources(false);
        let mut seen = Vec::new();
        for page in 0..=1 {
            tools.hub.dashboard.page = page;
            let board = tools.dashboard();
            if page == 0 {
                assert_eq!(board.visible(), first);
            }
            for (i, panel) in board.visible().iter().enumerate() {
                assert!(!seen.contains(panel));
                seen.push(*panel);
                let (x, y, w, h) = board.rect(i);
                assert_eq!(
                    tools.hit(Dashboard, x + w * 0.5, y + h * 0.5),
                    board.action(i)
                );
            }
        }
        assert_eq!(
            seen.len(),
            if tools.hub.dashboard_companion() {
                6
            } else {
                7
            }
        );
    }
}

#[test]
fn grid_and_compact_keep_all_card_actions_and_timer_targets_in_bounds() {
    use crate::tools::Action;
    let mut tools = Tools::default();
    demo(&mut tools);
    for theme in [
        Theme::Adaptive,
        Theme::Mist,
        Theme::Vinyl,
        Theme::Glass,
        Theme::Black,
        Theme::Liquid,
        Theme::Aura,
    ] {
        tools.hub.style.theme = theme;
        for (layout, capacity) in [("grid", 4), ("compact", 7)] {
            tools.hub.dashboard.set_layout(layout, "monitor");
            for count in 0..=7 {
                tools.hub.dashboard.configure(
                    false,
                    |_, rank| if rank <= count as f64 { rank } else { 0. },
                );
                for duet in [false, true] {
                    tools.hub.style.duet = duet;
                    let separate = tools.hub.dashboard_companion();
                    let expected = count - usize::from(separate);
                    let mut seen = Vec::new();
                    for page in 0..expected.max(1).div_ceil(capacity) {
                        tools.hub.dashboard.page = page;
                        let b = tools.dashboard();
                        assert_eq!(b.capacity(), capacity);
                        assert_eq!(b.page, page);
                        assert_eq!(b.paged(), expected > capacity);
                        for i in 0..b.count() {
                            let (x, y, w, h) = b.rect(i);
                            assert!(x >= 80. && x + w <= 432. && y >= 46. && y + h <= 216.);
                            assert!(w > 0. && h > 0.);
                            let hit = |x, y| tools.hit(Panel::Dashboard, x, y);
                            assert_eq!(hit(x + w / 2., y + h / 2.), b.action(i));
                            if let Some(panel) = b.visible().get(i) {
                                assert!(!seen.contains(panel));
                                seen.push(*panel);
                                assert_eq!((w, h), (b.rect(0).2, b.rect(0).3));
                                if *panel == Panel::Focus {
                                    let (cx, cy, r) = b.focus_button(i).unwrap();
                                    assert!(
                                        cx - r >= x
                                            && cx + r <= x + w
                                            && cy - r >= y
                                            && cy + r <= y + h
                                    );
                                    assert_eq!(hit(cx, cy), Some(Action::ToggleFocus));
                                    assert_eq!(
                                        hit(cx + r + 1., cy),
                                        Some(Action::Select(Panel::Focus))
                                    );
                                }
                            }
                        }
                    }
                    assert_eq!(seen.len(), expected);
                    if separate {
                        assert!(!seen.contains(&Panel::Focus));
                    }
                }
            }
        }
    }
}
