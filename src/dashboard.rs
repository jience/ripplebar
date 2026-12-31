//! The dashboard projects existing data only. It never enables a source or
//! reads a file, and the same list drives drawing, pointer hits and keyboard use.
use crate::{
    hub::{self, Entry, Hub, Theme},
    i18n::tr,
    tools::{Action, Panel, Tools},
    usage::{NAMES, Record},
    weather::{Status, condition},
};

const WIDGETS: [(Panel, &str); 7] = [
    (Panel::Weather, "dashboardWeather"),
    (Panel::Focus, "dashboardFocus"),
    (Panel::Agenda, "dashboardAgenda"),
    (Panel::Transfers, "dashboardTransfers"),
    (Panel::Usage, "dashboardAi"),
    (Panel::Files, "dashboardFiles"),
    (Panel::Monitor, "dashboardMonitor"),
];
const PAGE: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DashboardLayout {
    Auto,
    Grid,
    Compact,
}

pub struct Dashboard {
    order: Vec<Panel>,
    smart: bool,
    pub page: usize,
    layout: DashboardLayout,
    featured: Option<Panel>,
    // Only presence flags cross from Tools into the layout calculation.
    music: bool,
    files: bool,
    ai: bool,
}

impl Default for Dashboard {
    fn default() -> Self {
        Self {
            order: WIDGETS.map(|p| p.0).to_vec(),
            smart: true,
            page: 0,
            layout: DashboardLayout::Auto,
            featured: None,
            music: false,
            files: false,
            ai: false,
        }
    }
}

impl Dashboard {
    pub fn set_layout(&mut self, layout: &str, featured: &str) {
        let layout = match layout {
            "grid" => DashboardLayout::Grid,
            "compact" => DashboardLayout::Compact,
            _ => DashboardLayout::Auto,
        };
        let featured = WIDGETS
            .iter()
            .find_map(|&(p, _)| (p.key() == featured).then_some(p));
        if self.layout != layout || (layout == DashboardLayout::Auto && self.featured != featured) {
            self.page = 0;
        }
        self.layout = layout;
        self.featured = featured;
    }

    pub fn layout_key(&self) -> &'static str {
        match self.layout {
            DashboardLayout::Grid => "grid",
            DashboardLayout::Compact => "compact",
            DashboardLayout::Auto => "auto",
        }
    }

    pub fn featured_key(&self) -> &'static str {
        self.featured.map_or("auto", Panel::key)
    }

    pub fn configure(&mut self, smart: bool, rank: impl Fn(&str, f64) -> f64) {
        let mut sorted: Vec<_> = WIDGETS
            .into_iter()
            .enumerate()
            .map(|(i, (panel, key))| (panel, rank(key, (i + 1) as f64) as u8))
            .filter(|v| v.1 > 0)
            .collect();
        sorted.sort_by_key(|v| v.1);
        let order: Vec<_> = sorted.into_iter().map(|v| v.0).collect();
        if self.order != order || self.smart != smart {
            self.order = order;
            self.smart = smart;
            self.page = 0;
        }
    }
}

fn upcoming(h: &Hub) -> Option<&Entry> {
    h.agenda
        .entries
        .iter()
        .filter(|e| e.at >= h.at && e.at > 0)
        .min_by_key(|e| e.at)
}

fn transfer(h: &Hub) -> Option<&Entry> {
    h.transfers.entries.iter().find(|e| e.progress != Some(1.))
}

impl Hub {
    pub fn dashboard_enabled(&self, panel: Panel) -> bool {
        !self.sharing
            && self.tabs.contains(&Panel::Dashboard)
            && self.tabs.contains(&panel)
            && self.dashboard.order.contains(&panel)
    }

    fn dashboard_widget_ready(&self, panel: Panel, files: bool, ai: bool) -> bool {
        self.tabs.contains(&panel)
            && match panel {
                Panel::Weather => self.weather.report.is_some(),
                Panel::Focus => self.focus.started || self.focus.total >= 60,
                Panel::Agenda => {
                    self.deadline > self.at || self.calendar && upcoming(self).is_some()
                }
                Panel::Transfers => self.progress && transfer(self).is_some(),
                Panel::Usage => ai,
                Panel::Files => files,
                // The first visible frame starts sampling.
                Panel::Monitor => true,
                _ => false,
            }
    }

    fn agenda_soon(&self) -> bool {
        self.deadline > self.at
            || self.calendar && upcoming(self).is_some_and(|event| event.at - self.at <= 900)
    }

    pub fn dashboard_companion(&self) -> bool {
        if self.style.theme != Theme::Adaptive
            || !self.style.duet
            || !self.focus.started
            || !self.dashboard_enabled(Panel::Focus)
        {
            return false;
        }
        self.dashboard.order.iter().any(|&p| {
            p != Panel::Focus
                && (self.dashboard.music
                    || p == Panel::Transfers
                    || p == Panel::Agenda && self.agenda_soon())
                && self.dashboard_widget_ready(p, self.dashboard.files, self.dashboard.ai)
        })
    }

    pub fn dashboard_items(&self, files: usize, has_ai: bool) -> Vec<Panel> {
        if self.sharing || !self.tabs.contains(&Panel::Dashboard) {
            return Vec::new();
        }
        let mut items: Vec<_> = self
            .dashboard
            .order
            .iter()
            .copied()
            .filter(|&p| self.dashboard_widget_ready(p, files > 0, has_ai))
            .collect();
        if self.dashboard.smart {
            let soon = self.agenda_soon();
            items.sort_by_key(|p| match p {
                Panel::Agenda if soon => 0,
                Panel::Focus if self.focus.running => 1,
                Panel::Transfers => 2,
                _ => 3,
            });
        }
        items
    }
}

pub struct Board {
    pub panels: Vec<Panel>,
    pub page: usize,
    pub(crate) layout: DashboardLayout,
    featured: bool,
    companion: bool,
    timer: Option<Theme>,
}

impl Board {
    pub(crate) fn capacity(&self) -> usize {
        match self.layout {
            DashboardLayout::Compact => WIDGETS.len(),
            DashboardLayout::Auto if self.companion => PAGE - 1,
            _ => PAGE,
        }
    }
    pub fn visible(&self) -> &[Panel] {
        let size = self.capacity();
        &self.panels[self.page * size..self.panels.len().min((self.page + 1) * size)]
    }
    pub fn paged(&self) -> bool {
        self.panels.len() > self.capacity()
    }
    pub fn count(&self) -> usize {
        self.visible().len().max(1) + usize::from(self.paged())
    }

    pub fn action(&self, index: usize) -> Option<Action> {
        if let Some(p) = self.visible().get(index) {
            Some(Action::Select(*p))
        } else if index == 0 {
            Some(Action::Settings)
        } else if self.paged() && index == self.visible().len() {
            Some(Action::Next)
        } else {
            None
        }
    }
    pub fn rect(&self, index: usize) -> (f64, f64, f64, f64) {
        let count = self.visible().len();
        let height = if self.paged() { 139. } else { 164. };
        if count == 0 {
            return (186., 146., 140., 34.);
        }
        if index == count {
            return (193., 185., 126., 31.);
        }
        if count == 1 {
            return (80., 46., 352., height);
        }
        if self.layout != DashboardLayout::Auto {
            let rows = count.div_ceil(2) as f64;
            let gap = if self.layout == DashboardLayout::Compact {
                5.
            } else {
                8.
            };
            let pitch = (height + gap) / rows;
            return (
                80. + (index % 2) as f64 * 180.,
                46. + (index / 2) as f64 * pitch,
                172.,
                pitch - gap,
            );
        }
        if self.companion {
            let top = height - 54.;
            return match (count, index) {
                (2, 0) => (80., 46., 352., top),
                (3, 0) => (80., 46., 226., top),
                (3, 1) => (306., 46., 126., top),
                _ => (80., 52. + top, 352., 48.),
            };
        }
        let featured = self.featured && self.page == 0;
        let first = match (count, featured) {
            (2, true) => 200.,
            (2, false) => 172.,
            (_, true) => 156.,
            _ => 145.,
        };
        if index == 0 {
            return (80., 46., first, height);
        }
        let pitch = (height + 6.) / (count - 1) as f64;
        (
            88. + first,
            46. + (index - 1) as f64 * pitch,
            344. - first,
            pitch - 6.,
        )
    }
    pub fn focus_button(&self, index: usize) -> Option<(f64, f64, f64)> {
        let theme = self.timer?;
        if self.visible().get(index) != Some(&Panel::Focus) {
            return None;
        }
        let (x, y, w, h) = self.rect(index);
        let cy = y + h * 0.5;
        if self.layout != DashboardLayout::Auto {
            let radius = (h * 0.36).clamp(12., 18.);
            return Some((x + 7. + radius, cy, radius));
        }
        let large = index == 0 || self.visible().len() == 2;
        match theme {
            Theme::Adaptive | Theme::Mist if large => {
                Some((x + w * 0.5, cy + dial_radius(w, h) * 0.45, 12.))
            }
            Theme::Mist => Some((x + 26., cy, (h * 0.39).min(18.))),
            _ => None,
        }
    }
    pub fn hit(&self, x: f64, y: f64) -> Option<Action> {
        (0..self.count()).find_map(|i| {
            let (l, t, w, h) = self.rect(i);
            if (l..l + w).contains(&x) && (t..t + h).contains(&y) {
                if self
                    .focus_button(i)
                    .is_some_and(|(cx, cy, r)| (x - cx).hypot(y - cy) <= r)
                {
                    Some(Action::ToggleFocus)
                } else {
                    self.action(i)
                }
            } else {
                None
            }
        })
    }
}

pub fn dial_radius(w: f64, h: f64) -> f64 {
    (w.min(h) * 0.46).min(70.)
}

pub struct Metric {
    pub title: String,
    pub value: String,
    pub note: String,
    pub percent: Option<f64>,
}

impl Tools {
    pub fn sync_dashboard_sources(&mut self, music: bool) {
        self.hub.dashboard.music = music;
        self.hub.dashboard.files = !self.shelf.paths.is_empty();
        self.hub.dashboard.ai = music
            && self.hub.focus.started
            && self.hub.dashboard_enabled(Panel::Usage)
            && self.dashboard_ai().is_some();
    }
    pub fn dashboard_monitor_visible(&self, mode: crate::model::Mode, inline: bool) -> bool {
        use crate::model::Mode;
        if !self.hub.dashboard_enabled(Panel::Monitor) {
            return false;
        }
        match mode {
            Mode::Panel(Panel::Dashboard) if self.hub.more_cursor.is_none() => {
                self.dashboard().visible().contains(&Panel::Monitor)
            }
            Mode::Live(Panel::Dashboard) => self
                .dashboard_sources()
                .iter()
                .take(if inline { 2 } else { 3 })
                .any(|p| *p == Panel::Monitor),
            _ => false,
        }
    }

    fn dashboard_ai(&self) -> Option<(usize, Record)> {
        self.usage
            .visible()
            .find_map(|i| self.usage.valid(i).map(|r| (i, r)))
    }
    pub fn dashboard_sources(&self) -> Vec<Panel> {
        self.hub
            .dashboard_items(self.shelf.paths.len(), self.dashboard_ai().is_some())
    }
    pub fn dashboard(&self) -> Board {
        self.dashboard_for(self.hub.dashboard_companion())
    }
    pub fn dashboard_for(&self, side_focus: bool) -> Board {
        let mut panels = self.dashboard_sources();
        if side_focus {
            panels.retain(|p| *p != Panel::Focus);
        }
        let mut board = Board {
            panels,
            page: 0,
            layout: self.hub.dashboard.layout,
            featured: false,
            companion: side_focus,
            timer: self.hub.focus.started.then_some(self.hub.style.theme),
        };
        let capacity = board.capacity();
        board.page = self
            .hub
            .dashboard
            .page
            .min(board.panels.len().saturating_sub(1) / capacity);
        if board.layout != DashboardLayout::Auto {
            return board;
        }
        // Filter and separate the timer before promoting the chosen card.
        // Preserve the order of the other items, including a manual drag order.
        if let Some(index) = self
            .hub
            .dashboard
            .featured
            .and_then(|wanted| board.panels.iter().position(|p| *p == wanted))
        {
            board.panels[..=index].rotate_right(1);
            board.featured = true;
        }
        // Priority decides which other cards make the first page. The visual
        // arrangement must not demote an urgent task to the second page.
        if self.hub.dashboard.smart {
            let first = board.panels.len().min(capacity);
            let leading = &mut board.panels[usize::from(board.featured)..first];
            let order: &[Panel] = match self.hub.style.theme {
                Theme::Adaptive if side_focus => &[Panel::Agenda, Panel::Weather, Panel::Transfers],
                Theme::Adaptive if self.hub.focus.started && leading.contains(&Panel::Weather) => {
                    &[
                        Panel::Focus,
                        Panel::Weather,
                        Panel::Agenda,
                        Panel::Transfers,
                    ]
                }
                Theme::Mist => &[
                    Panel::Weather,
                    Panel::Focus,
                    Panel::Agenda,
                    Panel::Transfers,
                ],
                _ => &[],
            };
            if !order.is_empty() {
                leading.sort_by_key(|p| order.iter().position(|q| q == p).unwrap_or(order.len()));
            }
        }
        board
    }
    pub fn metric(&self, p: Panel) -> Metric {
        let h = &self.hub;
        let mut metric = Metric {
            title: p.title().into(),
            value: "—".into(),
            note: String::new(),
            percent: None,
        };
        match p {
            Panel::Weather => {
                if let Some(r) = &h.weather.report {
                    metric.title = r.city.clone();
                    metric.value = h.weather.temp(r.temp);
                    metric.note = if h.weather.status == Status::Stale {
                        h.weather.message().into()
                    } else {
                        format!(
                            "{}  {} / {}",
                            condition(r.code),
                            h.weather.temp(r.days[0].high),
                            h.weather.temp(r.days[0].low)
                        )
                    };
                }
            }
            Panel::Focus => {
                if h.focus.started {
                    metric.value = hub::clock(h.focus.seconds);
                    metric.note = tr(if !h.focus.running {
                        "已暂停"
                    } else if h.focus.on_break {
                        "休息"
                    } else {
                        "专注中"
                    })
                    .into();
                    metric.percent =
                        Some(1. - h.focus.seconds as f64 / h.focus.duration().max(1) as f64);
                } else {
                    metric.value = format!("{} min", h.focus.total / 60);
                    metric.note = tr("今日专注").into();
                }
            }
            Panel::Agenda => {
                let event = upcoming(h).filter(|_| h.calendar);
                if h.deadline > h.at && event.is_none_or(|e| e.at > h.deadline) {
                    metric.value = hub::clock(h.deadline - h.at);
                    metric.note = tr("倒计时").into();
                } else if let Some(e) = event {
                    metric.value = format!("{} min", (e.at - h.at).div_ceil(60));
                    metric.note = if h.privacy {
                        tr("下一项日程").into()
                    } else {
                        e.title.clone()
                    };
                }
            }
            Panel::Transfers => {
                if let Some(e) = transfer(h) {
                    metric.percent = e.progress;
                    metric.value = e
                        .progress
                        .map_or_else(|| tr("进行中").into(), |v| format!("{:.0}%", v * 100.));
                    metric.note = if h.privacy {
                        p.title().into()
                    } else {
                        e.title.clone()
                    };
                }
            }
            Panel::Usage => {
                if let Some((index, record)) = self.dashboard_ai() {
                    let r = record.overview(h.remaining);
                    metric.title = NAMES[index].into();
                    if r.balance() {
                        metric.value = r.amount(r.used);
                        metric.note = r.label().into();
                    } else {
                        metric.percent = Some(r.percent() / 100.);
                        metric.value = format!("{:.0}%", r.percent().floor());
                        metric.note = format!(
                            "{} · {}",
                            r.caption(index),
                            tr(if h.remaining { "剩余" } else { "已用" })
                        );
                    }
                }
            }
            Panel::Files => {
                metric.value = self.shelf.paths.len().to_string();
                metric.note = tr("已暂存").into();
            }
            Panel::Monitor => {
                let sample = self.monitor.last();
                metric.title = "CPU".into();
                metric.percent = sample.cpu;
                if let Some(cpu) = sample.cpu {
                    metric.value = format!("{:.0}%", cpu * 100.);
                }
                if let Some((used, total)) = sample.memory {
                    metric.note = format!("{}  {:.0}%", tr("内存"), used / total * 100.);
                }
            }
            _ => {}
        }
        metric
    }
    pub fn dashboard_clock(&self) -> String {
        self.dashboard_sources()
            .iter()
            .take(2)
            .map(|&p| {
                let metric = self.metric(p);
                match p {
                    Panel::Weather => format!(
                        "{}{}{}",
                        if self.hub.weather.status == Status::Stale {
                            "~"
                        } else {
                            ""
                        },
                        metric.value,
                        if self.hub.weather.fahrenheit {
                            "F"
                        } else {
                            "C"
                        }
                    ),
                    Panel::Monitor => format!("CPU {}", metric.value),
                    Panel::Usage => format!("AI {}", metric.value),
                    Panel::Focus => format!("◷ {}", metric.value),
                    Panel::Files => format!("{} {}", p.tab_label(), metric.value),
                    Panel::Transfers => format!("↓ {}", metric.value),
                    _ => format!("◴ {}", metric.value),
                }
            })
            .collect::<Vec<_>>()
            .join("|")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        hub::Theme,
        model::{Layout, Mode, Notice, Pair, Side, Ui},
        tools::Panel::*,
    };

    fn active() -> Tools {
        let mut tools = Tools::default();
        let h = &mut tools.hub;
        h.at = 500;
        h.calendar = true;
        h.agenda.entries = vec![
            Entry::new("old", "past", "", 499),
            Entry::new("later", "later", "", 5000),
            Entry::new("next", "meeting", "", 1401),
        ];
        h.focus.action(0, h.at);
        h.progress = true;
        h.transfers.entries = vec![
            Entry {
                progress: Some(1.),
                ..Entry::default()
            },
            Entry {
                progress: Some(0.72),
                ..Entry::new("download", "book.pdf", "", 500)
            },
        ];
        tools.usage.records[1] = Some(Record::manual(42.));
        tools.shelf.paths.push("private.txt".into());
        tools
    }

    #[test]
    fn priority_respects_time_and_stable_manual_order() {
        let mut tools = active();
        tools.hub.style.duet = false;
        assert_eq!(
            tools.dashboard().panels,
            [Focus, Transfers, Agenda, Usage, Files, Monitor]
        );
        tools.hub.at += 1;
        assert_eq!(
            tools.dashboard().visible(),
            [Agenda, Focus, Transfers, Usage]
        );
        assert_eq!(tools.metric(Agenda).note, "meeting");
        assert_eq!(tools.metric(Agenda).value, "15 min");
        tools.hub.deadline = 561;
        assert_eq!(tools.metric(Agenda).value, hub::clock(60));
        tools.hub.dashboard.configure(false, |key, _| match key {
            "dashboardFiles" => 1.,
            "dashboardFocus" => 0.,
            _ => 2.,
        });
        assert_eq!(
            tools.dashboard().panels,
            [Files, Agenda, Transfers, Usage, Monitor]
        );
        tools.hub.dashboard.page = 1;
        tools.hub.dashboard.configure(true, |_, rank| rank);
        assert_eq!(tools.hub.dashboard.page, 0);
        tools.hub.calendar = false;
        assert_eq!(tools.dashboard().panels[0], Agenda);
        tools.hub.deadline = 0;
        tools.hub.progress = false;
        tools.hub.tabs.retain(|p| *p != Monitor);
        assert_eq!(tools.dashboard().panels, [Focus, Usage, Files]);
    }

    #[test]
    fn dashboard_redacts_private_labels_and_excludes_unavailable_sources() {
        let mut t = active();
        assert_eq!(t.metric(Transfers).note, "book.pdf");
        assert_eq!(t.metric(Files).value, "1");
        assert_eq!(t.metric(Usage).value, "42%");
        t.hub.privacy = true;
        assert_ne!(t.metric(Agenda).note, "meeting");
        assert_ne!(t.metric(Transfers).note, "book.pdf");
        assert!(!t.metric(Files).note.contains("private"));
        let compact = t.dashboard_clock();
        assert_eq!(compact.split('|').count(), 2);
        assert!(compact.ends_with("↓ 72%"));
        t.usage.services[1].enabled = false;
        t.hub.transfers.entries.pop();
        t.hub.at = 5100;
        assert_eq!(t.dashboard().panels, [Focus, Files, Monitor]);
        t.hub.sharing = true;
        assert!(t.dashboard().panels.is_empty());
        assert!(t.dashboard_clock().is_empty());
        t.hub.sharing = false;
        t.hub.tabs.retain(|p| *p != Dashboard);
        assert!(t.dashboard().panels.is_empty());
    }

    #[test]
    fn dashboard_hit_testing_follows_paging_and_live_removals() {
        let mut tools = active();
        tools.hub.style.duet = false;
        for page in [0, 1] {
            tools.hub.dashboard.page = page;
            let board = tools.dashboard();
            assert_eq!(board.count(), if page == 0 { 5 } else { 3 });
            for i in 0..board.count() {
                let (x, y, w, h) = board.rect(i);
                assert_eq!(
                    tools.hit(Dashboard, x + w / 2., y + h / 2.),
                    board.action(i)
                );
            }
            assert_eq!(board.action(board.count() - 1), Some(Action::Next));
            assert_eq!(
                tools.dashboard_monitor_visible(Mode::Panel(Dashboard), false),
                page == 1
            );
            assert!(!tools.dashboard_monitor_visible(Mode::Live(Dashboard), true));
        }
        tools.hub.more_cursor = Some(0);
        assert!(!tools.dashboard_monitor_visible(Mode::Panel(Dashboard), false));
        tools.hub.more_cursor = None;
        tools.hub.cursor = 4;
        tools.hub.tabs = vec![Dashboard, Focus, Monitor];
        let two = tools.dashboard();
        assert_eq!(two.rect(0).2, two.rect(1).2);
        assert_eq!(
            tools.hit(Dashboard, 166., 132.),
            Some(Action::Select(Focus))
        );
        assert_eq!(
            tools.hit(Dashboard, 346., 132.),
            Some(Action::Select(Monitor))
        );
        tools.hub.tabs = vec![Dashboard, Monitor];
        tools.normalize_panel(Dashboard);
        assert_eq!((tools.hub.dashboard.page, tools.hub.cursor), (0, 0));
        assert!(tools.dashboard_monitor_visible(Mode::Live(Dashboard), true));
        assert_eq!(
            tools.hit(Dashboard, 256., 120.),
            Some(Action::Select(Monitor))
        );
        tools.hub.dashboard.configure(true, |_, _| 0.);
        assert_eq!(tools.dashboard().count(), 1);
        assert_eq!(tools.hit(Dashboard, 256., 160.), Some(Action::Settings));
        assert_eq!(tools.hit(Dashboard, 256., 120.), None);
    }

    #[test]
    fn dashboard_clock_yields_to_messages_and_keeps_one_focus_timer() {
        let mut t = active();
        t.hub.style.theme = Theme::Adaptive;
        let mut ui = Ui {
            allowed: true,
            live: Some(Dashboard),
            ..Default::default()
        };
        ui.prefs.inline = true;
        let (mode, _) = ui.update_view(1., false, Some(&t.hub));
        assert_eq!(mode, Mode::Live(Dashboard));
        assert!(ui.inline_mode(mode));
        ui.clock_hover(true, 0., 2., false);
        let (mode, _) = ui.update_view(2., false, Some(&t.hub));
        assert_eq!(mode, Mode::Panel(Dashboard));
        let split = Layout::Pair(Pair::Tools(Dashboard, Side::Focus));
        assert_eq!(t.hub.layout(mode, false), split);
        assert!(!t.dashboard().panels.contains(&Focus));
        assert!(
            t.dashboard_clock()
                .contains(&hub::clock(t.hub.focus.seconds))
        );
        t.hub.progress = false;
        assert_eq!(t.hub.layout(mode, false), Layout::Standard);
        assert!(t.dashboard().panels.contains(&Focus));
        t.sync_dashboard_sources(true);
        assert_eq!(t.hub.layout(mode, true), split);
        t.hub.focus.reset();
        assert_eq!(
            t.hub.layout(mode, true),
            Layout::Pair(Pair::Tools(Dashboard, Side::Music))
        );
        ui.notice = Some(Notice::demo());
        assert_eq!(ui.update_view(3., false, Some(&t.hub)).0, Mode::Notice);
    }

    #[test]
    fn companion_requires_another_activity_and_an_enabled_main_widget() {
        let mut t = active();
        t.hub.progress = false;
        t.sync_dashboard_sources(false);
        assert!(!t.hub.dashboard_companion());
        t.hub.at += 1;
        assert!(t.hub.dashboard_companion());
        t.hub.calendar = false;
        assert!(!t.hub.dashboard_companion());
        t.hub.deadline = t.hub.at + 45;
        assert!(t.hub.dashboard_companion());
        t.hub.tabs = vec![Dashboard, Focus];
        t.sync_dashboard_sources(true);
        assert!(!t.hub.dashboard_companion());
        t.hub.tabs.push(Files);
        assert!(t.hub.dashboard_companion());
        t.shelf.paths.clear();
        t.sync_dashboard_sources(true);
        assert!(!t.hub.dashboard_companion());
        t.hub.tabs.push(Usage);
        t.sync_dashboard_sources(true);
        assert!(t.hub.dashboard_companion());
        t.hub.style.theme = Theme::Mist;
        assert!(!t.hub.dashboard_companion());
        t.hub.style.theme = Theme::Adaptive;
        t.hub.sharing = true;
        assert!(!t.hub.dashboard_companion());
        t.hub.sharing = false;
        t.hub.dashboard.configure(
            true,
            |key, rank| if key == "dashboardFocus" { 0. } else { rank },
        );
        assert!(!t.hub.dashboard_companion());
    }

    #[test]
    fn companion_layout_preserves_hits_and_manual_order_on_both_pages() {
        let mut t = active();
        t.hub.dashboard.configure(
            false,
            |key, rank| if key == "dashboardFiles" { 1. } else { rank },
        );
        assert_eq!(
            t.dashboard().panels,
            [Files, Agenda, Transfers, Usage, Monitor]
        );
        for page in [0, 1] {
            t.hub.dashboard.page = page;
            let b = t.dashboard();
            assert_eq!(b.visible().len(), 3 - page);
            for i in 0..b.count() {
                let (x, y, w, h) = b.rect(i);
                assert_eq!(t.hit(Dashboard, x + w / 2., y + h / 2.), b.action(i));
            }
            assert_eq!(b.action(b.count() - 1), Some(Action::Next));
        }
        t.hub.tabs = vec![Dashboard, Focus, Transfers];
        t.normalize_panel(Dashboard);
        assert_eq!(t.hub.dashboard.page, 0);
        assert_eq!(t.dashboard().visible(), [Transfers]);
    }

    #[test]
    fn only_the_timer_button_toggles_focus() {
        let mut t = active();
        t.hub.style.duet = false;
        for (theme, index) in [(Theme::Adaptive, 0), (Theme::Mist, 1)] {
            t.hub.style.theme = theme;
            t.hub.dashboard.configure(false, |key, rank| match key {
                "dashboardFocus" => (index + 1) as f64,
                "dashboardTransfers" => (2 - index) as f64,
                _ => rank,
            });
            let b = t.dashboard();
            let (x, y, r) = b.focus_button(index).unwrap();
            assert_eq!(t.hit(Dashboard, x, y), Some(Action::ToggleFocus));
            assert_eq!(t.hit(Dashboard, x + r + 1., y), Some(Action::Select(Focus)));
            assert_eq!(b.action(index), Some(Action::Select(Focus)));
        }
    }

    #[test]
    fn a_featured_card_is_promoted_without_changing_the_saved_order_or_summary() {
        let mut t = active();
        t.hub.style.duet = false;
        let source = t.dashboard_sources();
        let summary = t.dashboard_clock();
        t.hub.dashboard.page = 1;
        t.hub.dashboard.set_layout("auto", "monitor");
        assert_eq!(t.hub.dashboard.page, 0);
        assert_eq!(t.hub.dashboard.featured_key(), "monitor");
        assert_eq!(t.dashboard().panels[0], Monitor);
        assert!(t.dashboard().visible().contains(&Transfers));
        assert!(t.dashboard_monitor_visible(Mode::Panel(Dashboard), false));
        assert_eq!(t.dashboard_sources(), source);
        assert_eq!(t.dashboard_clock(), summary);
        t.hub.dashboard.set_layout("grid", "monitor");
        assert_eq!(t.dashboard().panels, source);
        t.hub.dashboard.page = 1;
        t.hub.dashboard.set_layout("grid", "focus");
        assert_eq!(t.dashboard().page, 1);
        t.hub.dashboard.set_layout("compact", "monitor");
        assert_eq!(t.dashboard().page, 0);
        assert_eq!(t.dashboard().panels, source);
        t.hub.dashboard.set_layout("unknown", "inbox");
        assert_eq!(t.hub.dashboard.layout_key(), "auto");
        assert_eq!(t.hub.dashboard.featured_key(), "auto");
        assert_eq!(t.dashboard().panels, source);
    }

    #[test]
    fn a_missing_or_separate_featured_widget_falls_back_to_the_normal_layout() {
        let mut t = active();
        let split = t.dashboard();
        assert!(!split.panels.contains(&Focus));
        t.hub.dashboard.set_layout("auto", "focus");
        assert_eq!(t.dashboard().panels, split.panels);
        assert!(!t.dashboard().featured);
        t.hub.dashboard.set_layout("auto", "monitor");
        let b = t.dashboard();
        assert_eq!(b.visible()[0], Monitor);
        assert!(b.rect(0).2 > b.rect(1).2);
        t.hub.tabs = vec![Dashboard, Focus, Files];
        assert!(!t.hub.dashboard_companion());
        let two = t.dashboard();
        assert_eq!(two.visible(), [Focus, Files]);
        assert_eq!(two.rect(0).2, two.rect(1).2);
        t.hub.dashboard.set_layout("auto", "files");
        let two = t.dashboard();
        assert_eq!(two.visible(), [Files, Focus]);
        assert!(two.rect(0).2 > two.rect(1).2);
        t.shelf.paths.clear();
        assert_eq!(t.dashboard().visible(), [Focus]);
        assert!(!t.dashboard().featured);
        t.shelf.paths.push("example".into());
        assert_eq!(t.dashboard().visible(), [Files, Focus]);
        t.hub.dashboard.configure(
            true,
            |key, rank| if key == "dashboardFiles" { 0. } else { rank },
        );
        assert!(!t.dashboard().featured);
        assert_eq!(t.dashboard().visible(), [Focus]);
    }

    #[test]
    fn manual_order_is_stable_across_layouts_and_after_a_companion_is_removed() {
        let mut t = active();
        t.hub.dashboard.configure(false, |_, rank| 8. - rank);
        for layout in ["auto", "grid", "compact"] {
            t.hub.dashboard.set_layout(layout, "auto");
            assert_eq!(
                t.dashboard().panels,
                [Monitor, Files, Usage, Transfers, Agenda]
            );
            t.hub.style.duet = false;
            let expected = [Monitor, Files, Usage, Transfers, Agenda, Focus];
            assert_eq!(t.dashboard().panels, expected);
            t.hub.dashboard.set_layout(layout, "ai");
            if layout == "auto" {
                assert_eq!(
                    t.dashboard().panels,
                    [Usage, Monitor, Files, Transfers, Agenda, Focus]
                );
            } else {
                assert_eq!(t.dashboard().panels, expected);
            }
            t.hub.style.duet = true;
        }
    }
}
