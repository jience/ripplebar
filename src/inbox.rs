//! Session-only notification history. App identity comes from the Shell, never
//! from the sender or the message title. History has no live notification actions.
use crate::{
    chat::Client,
    hub::{Hub, clock},
    i18n::tr,
    reminders::MINUTES,
    tools::Action,
};

const CAPACITY: usize = 30;
const DUPLICATE_SECS: u64 = 10;
const PAGE: usize = 3;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Apps,
    Group(u64),
    Later,
    Edit(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Show(Screen),
    Back,
    Indicators,
    Center,
    Read(u64),
    Clear(Option<u64>),
    Turn(isize),
    Change(u64, u8),
    Cancel(u64),
    Setup,
}

struct Message {
    id: u64,
    group: u64,
    source: String,
    name: String,
    title: String,
    body: String,
    at: u64,
    tray: bool,
}

#[derive(Default)]
pub struct History {
    entries: Vec<Message>,
    serial: u64,
    pub screen: Screen,
    page: usize,
    focus: Option<(usize, Command)>,
    feedback: Option<(u64, &'static str)>,
}

fn clean(text: &str, size: usize) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(size)
        .collect()
}

impl History {
    pub fn reset(&mut self) {
        self.screen = Screen::Apps;
        self.page = 0;
        self.focus = None;
        self.feedback = None;
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        if matches!(self.screen, Screen::Apps | Screen::Group(_)) {
            self.reset();
        }
    }
    pub fn expire(&mut self, at: u64, age: u64) -> bool {
        let before = self.entries.len();
        self.entries.retain(|m| at.saturating_sub(m.at) < age);
        self.entries.len() != before
    }
    fn insert(&mut self, mut msg: Message) {
        let recent =
            |m: &Message| m.source == msg.source && msg.at.saturating_sub(m.at) < DUPLICATE_SECS;
        // A tray animation has no content. Prefer a matching real notification
        // in either delivery order, without collapsing different real messages.
        if self.entries.iter().any(|m| {
            recent(m) && (msg.tray || !m.tray && m.title == msg.title && m.body == msg.body)
        }) {
            return;
        }
        self.serial += 1;
        msg.id = self.serial;
        msg.group = self
            .entries
            .iter()
            .find(|m| m.source == msg.source)
            .map_or(msg.id, |m| m.group);
        self.entries.retain(|m| !(m.tray && recent(m)));
        self.entries.insert(0, msg);
        self.entries.truncate(CAPACITY);
    }
}

impl Hub {
    pub fn record_app(&mut self, source: &str, text: &str, at: u64) {
        let (Some((key, name)), Some((title, body))) =
            (source.split_once('\t'), text.split_once('\t'))
        else {
            return;
        };
        self.record(key, name, title, body, at, false);
    }
    pub fn record_tray(&mut self, client: Client, at: u64) {
        let key = match client {
            Client::Wechat => "wechat",
            Client::DingTalk => "dingtalk",
        };
        self.record(key, client.name(), client.name(), tr("未读提醒"), at, true);
    }
    pub fn record(&mut self, key: &str, name: &str, title: &str, body: &str, at: u64, tray: bool) {
        if !self.history_enabled || self.sharing || title.trim().is_empty() {
            return;
        }
        let key = clean(key, 128).to_lowercase();
        let key = match Client::from_id(&key) {
            Some(Client::Wechat) => "wechat",
            Some(Client::DingTalk) => "dingtalk",
            None => &key,
        };
        let name = clean(name, 100);
        let source = if key.is_empty() {
            format!("name:{name}")
        } else {
            format!("app:{key}")
        };
        let name = Client::from_id(key).map_or_else(
            || {
                if name.is_empty() {
                    tr("通知").into()
                } else {
                    name
                }
            },
            |c| c.name().into(),
        );
        let (title, body) = if self.privacy {
            (name.clone(), tr("收到一条新通知").to_owned())
        } else {
            (clean(title, 512), clean(body, 512))
        };
        self.inbox.insert(Message {
            id: 0,
            group: 0,
            source,
            name,
            title,
            body,
            at,
            tray,
        });
    }
}

#[derive(Clone, Copy)]
pub enum Kind {
    Tab(bool),
    Link,
    Row,
    Button,
    Destructive,
}
pub struct Item {
    pub command: Command,
    pub kind: Kind,
    pub rect: (f64, f64, f64, f64),
    pub title: String,
    pub sub: String,
    pub meta: String,
}
impl Item {
    pub fn description(&self) -> String {
        match self.command {
            Command::Turn(-1) => tr("前一页").into(),
            Command::Turn(_) => tr("后一页").into(),
            _ => [&self.title, &self.sub, &self.meta]
                .into_iter()
                .filter(|s| !s.is_empty())
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(" · "),
        }
    }
}

pub struct InboxView {
    pub screen: Screen,
    pub items: Vec<Item>,
    pub empty: String,
    pub feedback: Option<&'static str>,
    pub detail: Option<(String, String, String)>,
    page: usize,
    pages: usize,
}

impl InboxView {
    pub fn description(&self, index: usize) -> Option<String> {
        let label = self.items.get(index)?.description();
        if let Some((title, body, remaining)) = &self.detail {
            Some(format!("{title} · {body} · {remaining} · {label}"))
        } else if let Some(status) = self.feedback {
            Some(format!("{status} · {label}"))
        } else {
            Some(label)
        }
    }
    pub fn hit(&self, x: f64, y: f64) -> Option<Action> {
        self.items.iter().find_map(|item| {
            let (l, t, w, h) = item.rect;
            ((l..l + w).contains(&x) && (t..t + h).contains(&y))
                .then_some(Action::Inbox(item.command))
        })
    }
    fn control(
        &mut self,
        command: Command,
        kind: Kind,
        rect: (f64, f64, f64, f64),
        title: impl Into<String>,
    ) {
        self.items.push(Item {
            command,
            kind,
            rect,
            title: title.into(),
            sub: String::new(),
            meta: String::new(),
        });
    }
    fn row(&mut self, i: usize, command: Command, title: &str, sub: &str, meta: String) {
        self.items.push(Item {
            command,
            kind: Kind::Row,
            rect: (81., 71. + 34. * i as f64, 350., 31.),
            title: title.to_owned(),
            sub: sub.to_owned(),
            meta,
        });
    }
    pub fn position(&self) -> String {
        if self.pages > 1 {
            format!("{}/{}", self.page + 1, self.pages)
        } else {
            String::new()
        }
    }
    fn paging(&mut self, length: usize) -> usize {
        self.pages = length.div_ceil(PAGE).max(1);
        self.page = self.page.min(self.pages - 1);
        self.page * PAGE
    }
    fn footer(&mut self, group: Option<u64>, has_history: bool) {
        let right = if self.pages > 1 { 308. } else { 431. };
        let width = right - 81.;
        if self.screen == Screen::Later {
            self.control(
                Command::Back,
                Kind::Button,
                (81., 177., width, 32.),
                tr("返回消息"),
            );
        } else if has_history {
            let half = (width - 6.) / 2.;
            self.control(
                Command::Center,
                Kind::Button,
                (81., 177., half, 32.),
                tr("通知中心"),
            );
            self.control(
                Command::Clear(group),
                Kind::Destructive,
                (87. + half, 177., half, 32.),
                tr(if group.is_some() {
                    "清除此组"
                } else {
                    "清空回看"
                }),
            );
        } else {
            self.control(
                Command::Center,
                Kind::Button,
                (81., 177., 172., 32.),
                tr("通知中心"),
            );
            self.control(
                Command::Setup,
                Kind::Button,
                (259., 177., 172., 32.),
                tr("设置"),
            );
        }
        if self.pages > 1 {
            if self.page > 0 {
                self.control(Command::Turn(-1), Kind::Button, (314., 177., 36., 32.), "‹");
            }
            if self.page + 1 < self.pages {
                self.control(Command::Turn(1), Kind::Button, (395., 177., 36., 32.), "›");
            }
        }
    }
}

impl Hub {
    // Every click, keyboard activation and paint uses this same projection. The
    // commands carry stable IDs so expiration cannot retarget a pending click.
    pub fn inbox_view(&self) -> InboxView {
        use Command::*;
        use Screen::*;
        let queue = self.reminders.pending();
        let history = &self.inbox.entries;
        let screen = match self.inbox.screen {
            Group(id) if !history.iter().any(|m| m.group == id) => Apps,
            Edit(id) if !queue.iter().any(|m| m.id == id) => Later,
            view => view,
        };
        let mut view = InboxView {
            screen,
            items: Vec::new(),
            empty: String::new(),
            feedback: self
                .inbox
                .feedback
                .filter(|(until, _)| screen == Later && self.at < *until)
                .map(|(_, s)| tr(s)),
            detail: None,
            page: self.inbox.page,
            pages: 1,
        };
        let due = |at: u64| {
            if at <= self.at {
                tr("等待提醒").into()
            } else {
                clock(at - self.at)
            }
        };
        if let Edit(id) = screen {
            if let Some(p) = queue.iter().find(|p| p.id == id) {
                view.detail = Some((p.notice.title.clone(), p.notice.body.clone(), due(p.due)));
            }
            for (i, minutes) in MINUTES.into_iter().enumerate() {
                view.control(
                    Change(id, minutes),
                    Kind::Button,
                    (81. + 118. * i as f64, 138., 113., 30.),
                    format!("{minutes} {}", tr("分钟后")),
                );
            }
            view.control(
                Cancel(id),
                Kind::Destructive,
                (81., 177., 350., 32.),
                tr("取消此提醒"),
            );
            view.control(
                Back,
                Kind::Link,
                (81., 43., 205., 25.),
                format!("‹  {}", tr("稍后提醒")),
            );
            return view;
        }
        let age = |at: u64| {
            let elapsed = self.at.saturating_sub(at);
            if elapsed < 60 {
                tr("刚刚").into()
            } else {
                format!("{}m", elapsed / 60)
            }
        };
        let mut selected = None;
        match screen {
            Apps => {
                let mut groups: Vec<(&Message, usize)> = Vec::new();
                for msg in history {
                    if let Some((_, count)) = groups.iter_mut().find(|(m, _)| m.group == msg.group)
                    {
                        *count += 1;
                    } else {
                        groups.push((msg, 1));
                    }
                }
                let start = view.paging(groups.len());
                for (i, (m, n)) in groups.into_iter().skip(start).take(PAGE).enumerate() {
                    let preview = if m.body.is_empty() {
                        m.title.clone()
                    } else if m.title == m.name {
                        m.body.clone()
                    } else {
                        format!("{} · {}", m.title, m.body)
                    };
                    let meta = if n > 1 {
                        format!("×{n}   {}", age(m.at))
                    } else {
                        age(m.at)
                    };
                    view.row(i, Show(Group(m.group)), &m.name, &preview, meta);
                }
                if history.is_empty() {
                    view.empty = tr(if self.history_enabled {
                        "暂无消息"
                    } else {
                        "请在设置中开启通知回看"
                    })
                    .into();
                }
            }
            Group(id) => {
                selected = Some(id);
                let rows: Vec<_> = history.iter().filter(|m| m.group == id).collect();
                let start = view.paging(rows.len());
                for (i, m) in rows.iter().skip(start).take(PAGE).enumerate() {
                    view.row(i, Read(m.id), &m.title, &m.body, age(m.at));
                }
                view.control(
                    Back,
                    Kind::Link,
                    (81., 43., 210., 25.),
                    format!("‹  {}", rows[0].name),
                );
            }
            Later => {
                let start = view.paging(queue.len());
                for (i, p) in queue.iter().skip(start).take(PAGE).enumerate() {
                    view.row(
                        i,
                        Show(Edit(p.id)),
                        &p.notice.title,
                        &p.notice.body,
                        due(p.due),
                    );
                }
                if queue.is_empty() {
                    view.empty = tr("暂无稍后提醒").into();
                }
            }
            Edit(_) => unreachable!(),
        }
        if selected.is_none() {
            view.control(
                Show(Apps),
                Kind::Tab(screen == Apps),
                (81., 43., 93., 25.),
                tr("按应用"),
            );
            let label = if queue.is_empty() {
                tr("稍后提醒").to_owned()
            } else {
                format!("{}  {}", tr("稍后提醒"), queue.len())
            };
            view.control(
                Show(Later),
                Kind::Tab(screen == Later),
                (176., 43., 119., 25.),
                label,
            );
        }
        if self.reminders.latest().is_some() && view.feedback.is_none() {
            view.control(
                Indicators,
                Kind::Link,
                (311., 43., 120., 25.),
                tr("清除提示"),
            );
        }
        view.footer(selected, !history.is_empty());
        view
    }

    pub fn normalize_inbox(&mut self) {
        let view = self.inbox_view();
        self.inbox.screen = view.screen;
        self.inbox.page = view.page;
        // A new notification can move a row or remove it altogether. Keep
        // keyboard focus on its identity and never fall through to Clear.
        if let Some((old, cmd)) = self.inbox.focus.filter(|_| self.keyboard) {
            if old == self.cursor {
                self.cursor = view
                    .items
                    .iter()
                    .position(|item| item.command == cmd)
                    .unwrap_or_default();
            }
        }
        self.cursor = self.cursor.min(view.items.len() - 1);
        self.inbox.focus = self
            .keyboard
            .then(|| (self.cursor, view.items[self.cursor].command));
    }

    pub fn manage_inbox(&mut self, command: Command, now: u64) {
        use Command::*;
        use Screen::*;
        self.inbox.feedback = None;
        let mut page = 0;
        let mut cursor = 0;
        let next = match command {
            Show(s) => s,
            Turn(delta) => {
                page = self.inbox.page.saturating_add_signed(delta);
                self.inbox.screen
            }
            Back => match self.inbox.screen {
                Edit(_) => {
                    page = self.inbox.page;
                    Later
                }
                Group(group) => {
                    let mut seen = Vec::new();
                    for msg in &self.inbox.entries {
                        if msg.group == group {
                            break;
                        }
                        if !seen.contains(&msg.group) {
                            seen.push(msg.group);
                        }
                    }
                    page = seen.len() / PAGE;
                    cursor = seen.len() % PAGE;
                    Apps
                }
                _ => Apps,
            },
            Clear(Some(group)) => {
                self.inbox.entries.retain(|m| m.group != group);
                Apps
            }
            Clear(None) => {
                self.inbox.clear();
                Apps
            }
            Change(id, minutes) => {
                if self.reminders.reschedule(id, minutes, now) {
                    self.inbox.feedback = Some((now.saturating_add(3), "提醒已改期"));
                }
                if let Some(index) = self.reminders.pending().iter().position(|p| p.id == id) {
                    page = index / PAGE;
                    cursor = index % PAGE;
                }
                Later
            }
            Cancel(id) => {
                if self.reminders.cancel_id(id) {
                    self.inbox.feedback = Some((now.saturating_add(3), "已取消提醒"));
                }
                page = self.inbox.page;
                Later
            }
            Indicators | Center | Setup | Read(_) => return,
        };
        if !matches!(next, Edit(_)) {
            self.inbox.page = page;
        }
        self.inbox.screen = next;
        self.inbox.focus = None;
        self.cursor = cursor;
        self.normalize_inbox();
    }
}
