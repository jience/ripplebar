//! The dashboard projects existing data only. It never enables a source or
//! reads a file, and the same list drives drawing, pointer hits and keyboard use.
use crate::{
    hub::{self, Entry, Hub},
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

pub struct Dashboard {
    order: Vec<Panel>,
    smart: bool,
    pub page: usize,
}

impl Default for Dashboard {
    fn default() -> Self {
        Self {
            order: WIDGETS.map(|p| p.0).to_vec(),
            smart: true,
            page: 0,
        }
    }
}

impl Dashboard {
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
            *self = Self {
                order,
                smart,
                page: 0,
            };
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

    pub fn dashboard_items(&self, files: usize, has_ai: bool) -> Vec<Panel> {
        if self.sharing || !self.tabs.contains(&Panel::Dashboard) {
            return Vec::new();
        }
        let due = self.calendar.then(|| upcoming(self)).flatten();
        let mut items: Vec<_> = self
            .dashboard
            .order
            .iter()
            .copied()
            .filter(|&p| {
                self.tabs.contains(&p)
                    && match p {
                        Panel::Weather => self.weather.report.is_some(),
                        Panel::Focus => self.focus.started || self.focus.total >= 60,
                        Panel::Agenda => due.is_some() || self.deadline > self.at,
                        Panel::Transfers => self.progress && transfer(self).is_some(),
                        Panel::Usage => has_ai,
                        Panel::Files => files > 0,
                        // The first visible frame starts sampling.
                        Panel::Monitor => true,
                        _ => false,
                    }
            })
            .collect();
        if self.dashboard.smart {
            items.sort_by_key(|p| match p {
                Panel::Agenda
                    if self.deadline > self.at
                        || due.is_some_and(|e| e.at.saturating_sub(self.at) <= 900) =>
                {
                    0
                }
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
}

impl Board {
    pub fn visible(&self) -> &[Panel] {
        &self.panels[self.page * PAGE..self.panels.len().min((self.page + 1) * PAGE)]
    }
    pub fn paged(&self) -> bool {
        self.panels.len() > PAGE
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
        if count == 2 {
            return (80. + index as f64 * 180., 46., 172., height);
        }
        if index == 0 {
            return (80., 46., 145., height);
        }
        let pitch = (height + 6.) / (count - 1) as f64;
        (233., 46. + (index - 1) as f64 * pitch, 199., pitch - 6.)
    }
    pub fn hit(&self, x: f64, y: f64) -> Option<Action> {
        (0..self.count()).find_map(|i| {
            let (l, t, w, h) = self.rect(i);
            if (l..l + w).contains(&x) && (t..t + h).contains(&y) {
                self.action(i)
            } else {
                None
            }
        })
    }
}

pub struct Metric {
    pub title: String,
    pub value: String,
    pub note: String,
    pub percent: Option<f64>,
}

impl Tools {
    pub fn normalize_panel(&mut self, p: Panel) {
        let count = match p {
            Panel::Weather => self.hub.action_count(p),
            Panel::Dashboard => {
                let board = self.dashboard();
                self.hub.dashboard.page = board.page;
                board.count()
            }
            _ => return,
        };
        self.hub.cursor = self.hub.cursor.min(count - 1);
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
                .dashboard()
                .panels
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
    pub fn dashboard(&self) -> Board {
        let panels = self
            .hub
            .dashboard_items(self.shelf.paths.len(), self.dashboard_ai().is_some());
        let page = self
            .hub
            .dashboard
            .page
            .min(panels.len().saturating_sub(1) / PAGE);
        Board { panels, page }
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
        let board = self.dashboard();
        board
            .panels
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
        assert_eq!(t.hub.layout(mode, false), Layout::Standard);
        assert_eq!(
            t.hub.layout(mode, true),
            Layout::Pair(Pair::Tools(Dashboard, Side::Music))
        );
        ui.notice = Some(Notice::demo());
        assert_eq!(ui.update_view(3., false, Some(&t.hub)).0, Mode::Notice);
    }
}
