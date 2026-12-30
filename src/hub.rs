//! Panels share one navigation order, one focus cursor and the same row geometry.
use crate::{
    art::Art,
    i18n::tr,
    tools::{Action, Panel},
};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

pub const TABS: [Panel; 13] = [
    Panel::Files,
    Panel::Focus,
    Panel::Inbox,
    Panel::Music,
    Panel::Agenda,
    Panel::Monitor,
    Panel::Clipboard,
    Panel::Usage,
    Panel::Devices,
    Panel::Transfers,
    Panel::Launcher,
    Panel::Weather,
    Panel::Dashboard,
];
impl Panel {
    pub fn tab_label(self) -> &'static str {
        tr(match self {
            Self::Files => "文件",
            Self::Focus => "专注",
            Self::Inbox => "消息",
            Self::Music => "音乐",
            Self::Agenda => "日程",
            Self::Monitor => "监控",
            Self::Clipboard => "剪贴",
            Self::Usage | Self::Detail(_) => "AI",
            Self::Devices => "设备",
            Self::Transfers => "传输",
            Self::Launcher => "启动",
            Self::Weather => "天气",
            Self::Dashboard => "首页",
        })
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Files => "files",
            Self::Focus => "focus",
            Self::Clipboard => "clipboard",
            Self::Inbox => "inbox",
            Self::Monitor => "monitor",
            Self::Music => "music",
            Self::Agenda => "agenda",
            Self::Usage | Self::Detail(_) => "ai",
            Self::Devices => "devices",
            Self::Transfers => "transfers",
            Self::Launcher => "launcher",
            Self::Weather => "weather",
            Self::Dashboard => "dashboard",
        }
    }
    pub fn parse(key: &str) -> Option<Self> {
        TABS.into_iter().find(|p| p.key() == key)
    }
    pub fn title(self) -> &'static str {
        tr(match self {
            Self::Files => "文件暂存",
            Self::Focus => "专注计时",
            Self::Clipboard => "剪贴板",
            Self::Inbox => "最近提醒",
            Self::Monitor => "系统监控",
            Self::Music => "音乐播放",
            Self::Agenda => "日程",
            Self::Usage | Self::Detail(_) => "AI 用量",
            Self::Devices => "音频设备",
            Self::Transfers => "传输",
            Self::Launcher => "快捷启动器",
            Self::Weather => "天气",
            Self::Dashboard => "智能首页",
        })
    }
}

pub fn state_file(name: &str) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|v| Path::new(&v).join(".local/state")))?;
    Some(base.join("island").join(name))
}
pub fn save(name: &str, data: &str) -> std::io::Result<()> {
    let path = state_file(name).ok_or(std::io::ErrorKind::NotFound)?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    let result = file
        .write_all(data.as_bytes())
        .and_then(|_| fs::rename(&tmp, &path));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
pub fn read(name: &str) -> String {
    state_file(name)
        .filter(|p| {
            p.symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() < 65536)
        })
        .and_then(|p| fs::read_to_string(p).ok())
        .unwrap_or_default()
}

pub fn clock(s: u64) -> String {
    format!("{:02}:{:02}", s / 60, s % 60)
}
#[derive(Debug, Default)]
pub struct Focus {
    pub work: u64,
    pub rest: u64,
    pub on_break: bool,
    pub seconds: u64,
    pub running: bool,
    pub started: bool,
    pub last: u64,
    pub total: u64,
    pub day: u64,
    pub quiet: bool,
    pub dnd: bool,
}
impl Focus {
    pub fn configure(&mut self, work: u64, rest: u64) {
        let previous = self.duration();
        self.work = work;
        self.rest = rest;
        if !self.started && self.duration() != previous {
            self.reset();
        }
    }
    pub fn adjust(&mut self, minutes: i64) {
        self.seconds = self
            .seconds
            .saturating_add_signed(minutes.saturating_mul(60))
            .clamp(1, 6 * 3600);
    }
    pub fn duration(&self) -> u64 {
        if self.on_break { self.rest } else { self.work }
    }
    pub fn reset(&mut self) {
        self.seconds = self.duration();
        self.running = false;
        self.started = false;
    }
    pub fn tick(&mut self, at: u64) -> bool {
        let local = unsafe {
            use crate::native::*;
            let dt = g_date_time_new_from_unix_local(at as i64);
            if dt.is_null() {
                at
            } else {
                let offset = g_date_time_get_utc_offset(dt) / 1_000_000;
                g_date_time_unref(dt);
                at.saturating_add_signed(offset)
            }
        };
        let elapsed = at.saturating_sub(self.last).min(self.seconds);
        if self.day != local / 86400 {
            self.day = local / 86400;
            self.total = 0;
        }
        self.last = at;
        if !self.running {
            return false;
        }
        if !self.on_break {
            self.total += elapsed.min(local % 86400);
        }
        self.seconds -= elapsed;
        if self.seconds > 0 {
            return false;
        }
        self.on_break = !self.on_break;
        self.reset();
        true
    }
    pub fn action(&mut self, button: usize, at: u64) {
        self.tick(at);
        match button {
            0 => {
                self.running = !self.running;
                self.started = true;
            }
            1 => {
                self.seconds = (self.seconds + 300).min(6 * 3600);
            }
            2 => {
                self.on_break = false;
                self.reset();
            }
            3 => {
                self.on_break = !self.on_break;
                self.reset();
            }
            _ => {}
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub sub: String,
    pub at: u64,
    pub starred: bool,
    pub progress: Option<f64>,
    pub count: usize,
}
impl Entry {
    pub fn new(id: &str, title: &str, sub: &str, at: u64) -> Self {
        let clean = |s: &str| s.chars().filter(|c| !c.is_control()).take(256).collect();
        Self {
            id: id.into(),
            title: clean(title),
            count: 1,
            sub: clean(sub),
            at,
            ..Self::default()
        }
    }
}
#[derive(Default)]
pub struct Feed {
    pub entries: Vec<Entry>,
    pub page: usize,
}
impl Feed {
    pub fn update(&mut self, mut e: Entry) {
        if let Some(o) = self.entries.iter_mut().find(|r| r.id == e.id) {
            e.starred = o.starred;
            *o = e;
            return;
        }
        self.entries.insert(0, e);
        self.entries.truncate(40);
    }
    pub fn remove(&mut self, id: &str) {
        self.entries.retain(|e| e.id != id);
        self.page = self.page.min(self.entries.len().saturating_sub(1) / 3);
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        self.page = 0;
    }
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Black,
    Glass,
    Liquid,
    Aura,
    #[default]
    Adaptive,
    Vinyl,
}

impl Theme {
    pub fn parse(name: &str) -> Self {
        match name {
            "black" => Self::Black,
            "glass" => Self::Glass,
            "liquid" => Self::Liquid,
            "aura" => Self::Aura,
            "vinyl" => Self::Vinyl,
            _ => Self::Adaptive,
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Accent {
    #[default]
    Theme,
    Art,
    Custom(crate::art::Rgb),
}
impl Accent {
    pub fn parse(s: &str) -> Self {
        if s == "art" {
            return Self::Art;
        }
        if let Some(hex) = s
            .strip_prefix('#')
            .filter(|s| s.len() == 6 && s.bytes().all(|v| v.is_ascii_hexdigit()))
        {
            if let Ok(value) = u32::from_str_radix(hex, 16) {
                let channel = |shift: u32| ((value >> shift) & 255) as f64 / 255.;
                return Self::Custom((channel(16), channel(8), channel(0)));
            }
        }
        Self::Theme
    }

    pub fn resolve(self, cover: Option<&Art>, fallback: crate::art::Rgb) -> crate::art::Rgb {
        let (r, g, b) = match (self, cover) {
            (Self::Custom(rgb), _) => rgb,
            (Self::Art, Some(art)) => art.color,
            _ => return fallback,
        };
        let lum = 0.213 * r + 0.715 * g + 0.072 * b;
        if lum < 0.62 {
            let k = 0.38 / (1. - lum);
            (1. - k * (1. - r), 1. - k * (1. - g), 1. - k * (1. - b))
        } else {
            (r, g, b)
        }
    }
}

#[derive(Default)]
pub struct Style {
    pub spectrum: Option<[f64; 32]>,
    pub spectrum_style: String,
    pub spectrum_enabled: bool,
    pub liquid_tone: String,
    pub light_point: Option<(f64, f64)>,
    pub pinned: bool,
    pub hover_panel: bool,
    pub theme: Theme,
    pub accent: Accent,
    pub previous_cover: Option<Art>,
    pub previous_panel: Option<Panel>,
    pub hovered: Option<crate::model::Hit>,
    pub hover_at: f64,
    pub duet: bool,
    pub speed: f64,
    pub lite: bool,
    pub spinning: bool,
    pub changed: f64,
    pub direction: f64,
    pub clicked: Option<(f64, f64, f64)>,
    pub added: f64,
    pub cover_at: f64,
}
pub struct Hub {
    pub tabs: Vec<Panel>,
    /// Index in the open More menu, independent of the active tool's row cursor.
    pub more_cursor: Option<usize>,
    pub last: Panel,
    pub home: String,
    pub idle: String,
    pub style: Style,
    pub focus: Focus,
    pub clips: Feed,
    pub inbox: Feed,
    pub reminders: crate::reminders::Reminders,
    pub devices: Feed,
    pub agenda: Feed,
    pub weather: crate::weather::Weather,
    pub dashboard: crate::dashboard::Dashboard,
    pub weather_cities: usize,
    pub rain_threshold: Option<u8>,
    pub transfers: Feed,
    pub media: Feed,
    pub clip_enabled: bool,
    pub history_enabled: bool,
    pub sharing: bool,
    pub privacy: bool,
    pub calendar: bool,
    pub keyboard: bool,
    pub cursor: usize,
    pub query: String,
    pub editing: bool,
    pub at: u64,
    pub lyrics_on: bool,
    pub deadline: u64,
    pub agenda_lead: u64,
    pub progress: bool,
    pub rotate: u64,
    pub history_age: u64,
    pub favorites: Vec<String>,
    pub lyrics: Vec<(u64, String)>,
    pub song: String,
    pub thumb: BTreeMap<PathBuf, Art>,
    pub images: BTreeMap<String, Art>,
    pub view_days: usize,
    pub remaining: bool,
    pub flash: String,
    pub toast: Option<(String, String, Panel, f64)>,
}
impl Default for Hub {
    fn default() -> Self {
        let mut focus = Focus {
            work: 1500,
            rest: 300,
            quiet: true,
            ..Default::default()
        };
        focus.reset();
        Self {
            tabs: TABS.to_vec(),
            more_cursor: None,
            last: Panel::Files,
            home: "files".into(),
            idle: "auto".into(),
            style: Style {
                duet: true,
                speed: 1.,
                ..Default::default()
            },
            focus,
            clips: Feed::default(),
            inbox: Feed::default(),
            reminders: Default::default(),
            devices: Feed::default(),
            agenda: Feed::default(),
            weather: Default::default(),
            dashboard: Default::default(),
            weather_cities: 0,
            rain_threshold: None,
            transfers: Feed::default(),
            media: Feed::default(),
            clip_enabled: false,
            history_enabled: false,
            sharing: false,
            privacy: false,
            calendar: false,
            keyboard: false,
            cursor: 0,
            query: String::new(),
            editing: false,
            at: 0,
            lyrics_on: false,
            deadline: 0,
            agenda_lead: 300,
            progress: false,
            rotate: 0,
            history_age: 1800,
            favorites: vec![],
            lyrics: vec![],
            song: String::new(),
            thumb: BTreeMap::new(),
            images: BTreeMap::new(),
            view_days: 7,
            remaining: false,
            flash: String::new(),
            toast: None,
        }
    }
}
impl Hub {
    // The fourth slot is a direct tab until there are enough tools to need a menu.
    pub fn navigation(&self) -> impl Iterator<Item = (Action, f64, f64)> + '_ {
        self.tabs.iter().take(4).enumerate().map(|(i, &panel)| {
            let action = if i == 3 && self.tabs.len() > 4 {
                Action::More
            } else {
                Action::Select(panel)
            };
            (action, 78. + i as f64 * 68., if i == 3 { 86. } else { 68. })
        })
    }

    pub fn overflow(&self) -> &[Panel] {
        if self.tabs.len() > 4 {
            &self.tabs[3..]
        } else {
            &[]
        }
    }

    pub fn toggle_more(&mut self, panel: Panel) {
        self.more_cursor = if self.more_cursor.is_some()
            || self.overflow().is_empty()
            || matches!(panel, Panel::Detail(_))
        {
            None
        } else {
            Some(
                self.overflow()
                    .iter()
                    .position(|p| *p == panel)
                    .unwrap_or(0),
            )
        };
    }

    pub fn menu_items(&self, panel: Panel) -> impl Iterator<Item = (Panel, f64, f64, f64)> + '_ {
        let rows = self.overflow().len().div_ceil(2).max(4);
        let available = if panel == Panel::Monitor { 120. } else { 165. };
        let pitch = (available / rows as f64).floor();
        self.overflow().iter().enumerate().map(move |(i, &p)| {
            (
                p,
                80. + (i % 2) as f64 * 180.,
                46. + (i / 2) as f64 * pitch,
                pitch - 4.,
            )
        })
    }

    pub fn has_pages(&self, p: Panel) -> bool {
        self.rows(p).len() > 3
    }

    pub fn default_panel(&self) -> Panel {
        let preferred = Panel::parse(&self.home).unwrap_or(self.last);
        if self.tabs.contains(&preferred) {
            preferred
        } else {
            self.tabs[0]
        }
    }
    pub fn next(&self, p: Panel, delta: isize) -> Panel {
        let n = self
            .tabs
            .iter()
            .position(|v| v.key() == p.key())
            .unwrap_or(0);
        self.tabs[(n as isize + delta).rem_euclid(self.tabs.len() as isize) as usize]
    }
    pub fn feed(&self, p: Panel) -> Option<&Feed> {
        match p {
            Panel::Inbox => Some(&self.inbox),
            Panel::Clipboard => Some(&self.clips),
            Panel::Devices => Some(&self.devices),
            Panel::Agenda => Some(&self.agenda),
            Panel::Transfers => Some(&self.transfers),
            Panel::Music => Some(&self.media),
            _ => None,
        }
    }
    pub fn feed_mut(&mut self, p: Panel) -> Option<&mut Feed> {
        match p {
            Panel::Inbox => Some(&mut self.inbox),
            Panel::Clipboard => Some(&mut self.clips),
            Panel::Devices => Some(&mut self.devices),
            Panel::Agenda => Some(&mut self.agenda),
            Panel::Transfers => Some(&mut self.transfers),
            Panel::Music => Some(&mut self.media),
            _ => None,
        }
    }
    pub fn rows(&self, p: Panel) -> Vec<&Entry> {
        let Some(f) = self.feed(p) else { return vec![] };
        let mut v: Vec<_> = f
            .entries
            .iter()
            .filter(|r| {
                p != Panel::Clipboard
                    || self.query.is_empty()
                    || r.title.to_lowercase().contains(&self.query.to_lowercase())
            })
            .collect();
        if p == Panel::Clipboard || p == Panel::Music {
            v.sort_by_key(|r| !r.starred);
        }
        v
    }
    pub fn row(&self, p: Panel, i: usize) -> Option<&Entry> {
        self.rows(p).get(self.feed(p)?.page * 3 + i).copied()
    }
    pub fn page(&mut self, p: Panel, step: isize) {
        let last = self.rows(p).len().saturating_sub(1) / 3;
        if let Some(f) = self.feed_mut(p) {
            f.page = f.page.saturating_add_signed(step).min(last);
        }
    }
    pub fn hit(&self, p: Panel, x: f64, y: f64) -> Option<Action> {
        if p == Panel::Weather
            && self.weather.has_forecast()
            && (82. ..430.).contains(&x)
            && (44. ..170.).contains(&y)
        {
            return Some(Action::Button(2));
        }
        if p == Panel::Inbox && (42. ..68.).contains(&y) {
            if self.reminders.latest().is_some() && (170. ..270.).contains(&x) {
                return Some(Action::ClearUnread);
            }
            if self.reminders.next().is_some() && (270. ..434.).contains(&x) {
                return Some(Action::CancelReminder);
            }
        }
        if p == Panel::Monitor || !(82. ..430.).contains(&x) {
            return None;
        }
        if (174. ..214.).contains(&y) {
            let count = self.action_count(p);
            return Some(Action::Button(((x - 82.) / (348. / count as f64)) as usize));
        }
        if p == Panel::Focus {
            return None;
        }
        if (70. ..172.).contains(&y) {
            let i = ((y - 70.) / 34.) as usize;
            let row = self.row(p, i)?;
            return Some(
                if x > 394.
                    && (matches!(p, Panel::Clipboard | Panel::Music)
                        || row.id.starts_with("bt:")
                        || row.id.starts_with("todo:"))
                {
                    Action::Star(i)
                } else {
                    Action::Row(i)
                },
            );
        }
        None
    }
    pub fn action_count(&self, p: Panel) -> usize {
        if p == Panel::Weather {
            return 2
                + usize::from(self.weather.has_forecast())
                + usize::from(self.weather_cities > 1);
        }
        if matches!(
            p,
            Panel::Clipboard | Panel::Inbox | Panel::Agenda | Panel::Devices | Panel::Transfers
        ) && !self.has_pages(p)
        {
            2
        } else {
            4
        }
    }
    pub fn labels(&self, p: Panel) -> [&'static str; 4] {
        let labels = match p {
            Panel::Focus => [
                if self.focus.running {
                    "暂停"
                } else if self.focus.started {
                    "继续"
                } else {
                    "开始"
                },
                "+5 min",
                "结束",
                if self.focus.on_break {
                    "专注"
                } else {
                    "休息"
                },
            ],
            Panel::Clipboard => ["搜索", "清空", "‹", "›"],
            Panel::Inbox => ["通知中心", "清空", "‹", "›"],
            Panel::Agenda => ["+15 min", "日历", "‹", "›"],
            Panel::Weather => [
                if self.weather.needs_setup() {
                    "设置"
                } else {
                    "刷新"
                },
                if self.action_count(p) > 2 {
                    "Open-Meteo"
                } else {
                    "Open-Meteo ↗"
                },
                if self.weather.has_forecast() {
                    self.weather.page_label()
                } else {
                    "切换城市"
                },
                "切换城市",
            ],
            Panel::Devices => ["蓝牙", "声音", "‹", "›"],
            Panel::Transfers => ["下载目录", "清除完成", "‹", "›"],
            Panel::Music => ["随机", "循环", "− 🔈", "+ 🔈"],
            _ => ["固定", "预览", "复制路径", "撤销"],
        };
        labels.map(tr)
    }
    pub fn record(&mut self, title: &str, body: &str, at: u64) {
        if !self.history_enabled || self.sharing || title.is_empty() {
            return;
        }
        let body = if self.privacy {
            tr("收到一条新通知")
        } else {
            body
        };
        if self
            .inbox
            .entries
            .iter()
            .any(|e| e.title == title && e.sub == body && at.saturating_sub(e.at) < 10)
        {
            return;
        }
        let mut next = Entry::new("", title, body, at);
        if let Some(i) = self
            .inbox
            .entries
            .iter()
            .position(|e| e.title == next.title && at.saturating_sub(e.at) < 60)
        {
            next.count = self.inbox.entries.remove(i).count.saturating_add(1);
        }
        self.inbox.entries.insert(0, next);
        self.inbox.entries.truncate(30);
    }
    pub fn purge(&mut self) {
        self.weather.clear();
        self.inbox.clear();
        self.clips.clear();
        self.images.clear();
        self.query.clear();
        self.editing = false;
    }
    pub fn hint(&mut self, title: &str, text: &str, panel: Panel, t: f64) {
        self.toast = Some((title.to_owned(), text.to_owned(), panel, t + 4.));
    }
    pub fn lyric(&self, seconds: f64) -> Option<&str> {
        let index = self
            .lyrics
            .partition_point(|(ms, _)| *ms <= (seconds * 1000.) as u64);
        index.checked_sub(1).map(|i| self.lyrics[i].1.as_str())
    }
}
pub fn parse_lrc(text: &str) -> Vec<(u64, String)> {
    let mut lyrics = Vec::new();
    for line in text.lines().take(3000) {
        let mut stamps = vec![];
        let mut rest = line;
        while let Some((time, after)) = rest.strip_prefix('[').and_then(|s| s.split_once(']')) {
            rest = after;
            if let Some((m, s)) = time.split_once(':') {
                if let (Ok(m), Ok(s)) = (m.parse::<u32>(), s.parse::<f64>()) {
                    if (0. ..60.).contains(&s) {
                        stamps.push(u64::from(m) * 60000 + (s * 1000.).round() as u64);
                    }
                }
            }
            if stamps.len() >= 12 {
                break;
            }
        }
        for t in stamps {
            lyrics.push((t, rest.trim().chars().take(180).collect()));
        }
    }
    lyrics.sort_by_key(|l| l.0);
    lyrics
}

#[cfg(test)]
mod tests;
