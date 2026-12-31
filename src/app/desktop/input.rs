use super::*;
use crate::inbox::{Command, Screen};
use crate::tools::{Filter, Shelf};

impl App {
    pub(crate) fn toggle_running_focus(&mut self) {
        if self.tools.hub.focus.started && self.ui.allowed && !self.tools.hub.sharing {
            self.tools.hub.focus.action(0, usage::now());
            self.focus_changed();
            self.wake();
        }
    }
    pub(crate) fn switch_source(&mut self, delta: isize) {
        if self.ui.demo.is_some() || !self.ui.allowed || self.ui.dragging() {
            return;
        }
        let at = now();
        let current = self.ui.track(at).map(|t| t.owner.clone());
        if self
            .ui
            .players
            .switch(&self.media.peers, current.as_deref(), delta)
        {
            self.source_changed();
        }
    }

    fn source_changed(&mut self) {
        self.tools.hub.flash.clear();
        self.tools.hub.last_switch = now();
        if self.ui.pinned.is_some() {
            self.ui.pinned = self.ui.track(now()).map(|t| t.owner.clone());
        }
        self.refresh_sources();
        if self.ui.panel == Some(Panel::Music) {
            if let Some(t) = self.ui.track(now()) {
                let h = &mut self.tools.hub;
                let index = h
                    .rows(Panel::Music)
                    .iter()
                    .position(|row| row.id == t.owner);
                if let Some(i) = index {
                    h.media.page = i / 3;
                    h.cursor = i % 3;
                }
            }
        }
        self.wake();
    }

    pub(crate) fn adjust_option(&mut self, n: usize) {
        if !self.ui.allowed
            || self.ui.dragging()
            || !self.ui.track(now()).is_some_and(|t| t.supports(n))
        {
            return;
        }
        self.tools.hub.flash.clear();
        if let Some(t) = self.ui.demo.as_mut() {
            match n {
                0 => t.shuffle = t.shuffle.map(|v| !v),
                1 => {
                    t.repeat = match t.repeat.as_str() {
                        "None" => "Track",
                        "Track" => "Playlist",
                        _ => "None",
                    }
                    .into()
                }
                2 | 3 => {
                    t.volume = t
                        .volume
                        .map(|v| (v + if n == 2 { -0.05 } else { 0.05 }).clamp(0., 1.))
                }
                _ => {}
            }
        } else {
            bus::media_option(self, n);
        }
        self.wake();
    }
    pub(crate) fn tool_action(&mut self, action: Action) {
        let Mode::Panel(p) = self.mode else {
            return;
        };
        if action == Action::More {
            self.tools.shelf.filter_menu = false;
            // A click on a hover-opened monitor or usage view pins it until dismissal.
            if self.ui.panel.is_none() {
                self.panel(Some(p));
            }
            self.tools.hub.toggle_more(p);
            self.describe();
            return;
        }
        if let (Panel::Launcher, Action::Launch(index)) = (p, action) {
            if let Some(entry) = self.tools.launcher.entries.get(index) {
                if self.ui.allowed && self.tools.hub.tabs.contains(&Panel::Launcher) {
                    bus::desktop(self.conn, "launch", &entry.id);
                    self.panel(None);
                }
            } else if self.tools.launcher.entries.is_empty() {
                bus::send(self.conn, c"Preferences", 0);
            }
            return;
        }
        if p == Panel::Dashboard && matches!(action, Action::Next | Action::Prev) {
            let board = self.tools.dashboard();
            if board.paged() {
                self.tools.hub.dashboard.page = 1 - board.page;
                self.tools.hub.cursor = 0;
                self.describe();
            }
            return;
        }
        let h = &mut self.tools.hub;
        let s = &mut self.tools.shelf;
        match (p, action) {
            (_, Action::Settings) => bus::send(self.conn, c"Preferences", 0),
            (Panel::Inbox, Action::Inbox(cmd)) => {
                // A reminder may have fired or expired between press and release.
                if !h.inbox_view().items.iter().any(|item| item.command == cmd) {
                    return;
                }
                match cmd {
                    Command::Indicators => self.clear_chat_indicators(),
                    Command::Read(_) | Command::Center => {
                        self.panel(None);
                        bus::desktop(self.conn, "calendar", "");
                    }
                    Command::Setup => bus::send(self.conn, c"Preferences", 0),
                    _ => {
                        h.manage_inbox(cmd, usage::now());
                        self.reset_description();
                    }
                }
            }
            (_, Action::Close) => self.panel(None),
            (_, Action::Select(tab)) => self.panel(Some(tab)),
            (Panel::Files, Action::Button(9)) => s.show_preview(None),
            (Panel::Files, Action::CopyPath) => {
                let paths = s
                    .selected
                    .iter()
                    .map(|p| p.to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("\n");
                if !paths.is_empty() {
                    bus::desktop(self.conn, "copy-path", &paths);
                    s.feedback = tr("已复制").into();
                }
            }
            (Panel::Files, _) => {
                s.change(action);
                if matches!(
                    action,
                    Action::Filter(_)
                        | Action::Next
                        | Action::Prev
                        | Action::RemoveSelected
                        | Action::Clear
                        | Action::Undo
                ) {
                    h.cursor = 0;
                }
                if matches!(action, Action::Pin | Action::Remove(_)) {
                    persist_pins(&self.tools);
                }
                self.refresh_content(Some(p));
            }
            (Panel::Detail(_), Action::History) => {
                h.view_days = if h.view_days == 7 { 30 } else { 7 }
            }
            (Panel::Focus, Action::Button(n)) => {
                h.focus.action(n, usage::now());
                self.focus_changed();
            }
            (Panel::Music, Action::Button(n)) => self.adjust_option(n),
            (Panel::Music, Action::Prev | Action::Next) => {
                h.page(p, if action == Action::Prev { -1 } else { 1 });
                h.cursor = 0;
            }
            (Panel::Music, Action::Source(delta)) => self.switch_source(delta),
            (Panel::Clipboard, Action::Button(0)) => {
                h.editing = !h.editing;
                h.query.clear();
                h.clips.page = 0;
                if h.editing {
                    self.keyboard();
                }
            }
            (Panel::Clipboard, Action::Button(1)) => {
                h.clips.clear();
                h.images.clear();
                bus::desktop(self.conn, "clear-clips", "");
            }
            (Panel::Agenda, Action::Button(0)) => {
                h.deadline = if h.deadline == 0 {
                    usage::now() + 900
                } else {
                    0
                }
            }
            (Panel::Agenda, Action::Button(1)) => {
                self.panel(None);
                bus::desktop(self.conn, "calendar", "");
            }
            (Panel::Weather, Action::Button(0)) if h.weather.needs_setup() => {
                bus::send(self.conn, c"Preferences", 0);
            }
            (Panel::Weather, Action::Button(0)) => bus::desktop(self.conn, "weather-refresh", ""),
            (Panel::Weather, Action::Button(1)) => bus::desktop(self.conn, "weather-source", ""),
            (Panel::Weather, Action::Button(2)) if h.weather.has_forecast() => {
                h.weather.next_page()
            }
            (Panel::Weather, Action::Button(2 | 3)) if h.weather_cities > 1 => {
                bus::desktop(self.conn, "weather-next-city", "");
            }
            (Panel::Weather, _) => {}
            (Panel::Transfers, Action::Button(0)) => bus::desktop(self.conn, "downloads", ""),
            (Panel::Transfers, Action::Button(1)) => {
                h.transfers.entries.retain(|e| e.progress != Some(1.));
                h.page(p, 0);
            }
            (Panel::Devices, Action::Button(n @ 0..=1)) => bus::desktop(
                self.conn,
                if n == 0 {
                    "bluetooth"
                } else {
                    "sound-settings"
                },
                "",
            ),
            (_, Action::Button(n @ 2..=3)) => h.page(p, if n == 2 { -1 } else { 1 }),
            (_, Action::Star(i) | Action::Row(i)) => {
                let Some(row) = h.row(p, i).cloned() else {
                    return;
                };
                let star = matches!(action, Action::Star(_));
                match p {
                    Panel::Devices => bus::desktop(
                        self.conn,
                        if star { "disconnect" } else { "output" },
                        &row.id,
                    ),
                    Panel::Agenda => {
                        bus::desktop(self.conn, if star { "todo" } else { "join" }, &row.id)
                    }
                    Panel::Clipboard if star => {
                        if let Some(r) = h.clips.entries.iter_mut().find(|e| e.id == row.id) {
                            r.starred = !r.starred;
                        }
                        bus::desktop(self.conn, "star-clip", &row.id);
                    }
                    Panel::Clipboard => {
                        bus::desktop(self.conn, "paste", &row.id);
                        self.panel(None);
                    }
                    Panel::Transfers => bus::desktop(self.conn, "folder", &row.id),
                    Panel::Music if star => {
                        if let Some(t) = self.ui.players.get(&row.id) {
                            let key = song_id(t);
                            if h.favorites.contains(&key) {
                                h.favorites.retain(|s| s != &key);
                            } else {
                                h.favorites.insert(0, key);
                                h.favorites.truncate(100);
                            }
                            let _ = hub::save("favorites", &h.favorites.join("\n"));
                            self.refresh_content(Some(p));
                        }
                    }
                    Panel::Music => {
                        let chosen = self.ui.players.chosen.as_deref() == Some(&row.id);
                        if self
                            .ui
                            .players
                            .get(&row.id)
                            .is_some_and(|t| t.playing || t.paused)
                        {
                            self.ui.players.chosen = (!chosen).then_some(row.id);
                            self.source_changed();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    fn key(&mut self, key: u32, state: u32) {
        let Some(p) = self.ui.panel else {
            return;
        };
        if self.tools.arrange.drag.is_some() {
            if key == 0xff1b {
                self.tools.cancel_card();
                self.press = None;
                self.wake();
            }
            return;
        }
        self.tools.normalize_panel(p);
        let board = (p == Panel::Dashboard).then(|| self.tools.dashboard());
        let inbox = (p == Panel::Inbox).then(|| self.tools.hub.inbox_view());
        let h = &mut self.tools.hub;
        if let Some(i) = h.more_cursor {
            let n = h.overflow().len();
            match key {
                0xff1b | 0x6d => h.more_cursor = None,
                0xff0d | 0xff8d => {
                    if let Some(&target) = h.overflow().get(i) {
                        self.panel(Some(target));
                    }
                }
                0xff09 | 0xfe20 | 0xff51..=0xff54 if n > 0 => {
                    let delta = match key {
                        0xff52 => -2,
                        0xff54 => 2,
                        0xff51 | 0xfe20 => -1,
                        0xff09 if state & 1 != 0 => -1,
                        _ => 1,
                    };
                    h.more_cursor = Some((i as isize + delta).rem_euclid(n as isize) as usize);
                }
                _ => {}
            }
            self.describe();
            self.wake();
            return;
        }
        if p == Panel::Files && self.tools.shelf.filter_menu {
            let s = &mut self.tools.shelf;
            let n = Filter::ALL.len() + 1;
            let delta = match key {
                0xff52 => -2,
                0xff54 => 2,
                0xff51 | 0xfe20 => -1,
                0xff09 if state & 1 != 0 => -1,
                0xff53 | 0xff09 => 1,
                _ => 0,
            };
            s.filter_cursor = (s.filter_cursor as isize + delta).rem_euclid(n as isize) as usize;
            let cmd = match key {
                0xff1b => Some(Action::FilterMenu),
                0x66 if state & 4 != 0 => Some(Action::FilterMenu),
                0x61 if state & 4 != 0 => Some(Action::ToggleAll),
                0xff0d | 0xff8d | 0x20 => Some(Shelf::menu_action(s.filter_cursor)),
                _ => None,
            };
            if let Some(action) = cmd {
                self.tool_action(action);
            }
            self.describe();
            self.wake();
            return;
        }
        if h.editing && p == Panel::Clipboard {
            match key {
                0xff1b | 0xff0d => h.editing = false,
                0xff08 => {
                    h.query.pop();
                }
                _ => {
                    if let Some(ch) = char::from_u32(unsafe { gdk_keyval_to_unicode(key) })
                        .filter(|c| !c.is_control() && h.query.len() < 80)
                    {
                        h.query.push(ch);
                    }
                }
            }
            h.clips.page = 0;
            self.wake();
            return;
        }
        let i = h.cursor;
        let index = self.tools.shelf.file_index(i);
        let count = match p {
            Panel::Files => self.tools.shelf.page_count().max(1),
            Panel::Focus => 4,
            Panel::Weather => h.action_count(p),
            Panel::Music => h
                .media
                .entries
                .len()
                .saturating_sub(h.media.page * 3)
                .clamp(1, 3),
            Panel::Inbox => inbox.as_ref().map_or(1, |v| v.items.len()),
            Panel::Dashboard => board.as_ref().map_or(1, |b| b.count()),
            Panel::Usage => self.tools.usage.overview_items().count(),
            Panel::Detail(_) => 1,
            Panel::Launcher => self.tools.launcher.entries.len().max(1),
            _ => 3,
        };
        match key {
            0xff52 | 0xff54 if p == Panel::Dashboard && state & 1 != 0 => {
                if let Some((source, order)) = board
                    .as_ref()
                    .and_then(|b| b.shift_card(i, if key == 0xff52 { -1 } else { 1 }))
                {
                    self.save_card_order(source, &order);
                }
            }
            0x66 if p == Panel::Dashboard && state & 4 == 0 => {
                if let Some(&card) = board.as_ref().and_then(|b| b.visible().get(i)) {
                    self.feature_card(card);
                }
            }
            0x6d => h.toggle_more(p),
            0xff1b if p == Panel::Inbox && h.inbox.screen != Screen::Apps => {
                h.manage_inbox(Command::Back, usage::now())
            }
            0xff1b if self.tools.shelf.preview.is_some() => self.tools.shelf.show_preview(None),
            0xff1b => self.panel(None),
            0xff09 | 0xfe20 | 0xff51 | 0xff53 => {
                let next = h.next(
                    p,
                    if key == 0xff51 || key == 0xfe20 || state & 1 != 0 {
                        -1
                    } else {
                        1
                    },
                );
                self.panel(Some(next));
            }
            0xff52 | 0xff54 => h.cursor = (i + if key == 0xff52 { count - 1 } else { 1 }) % count,
            0xff55 | 0xff56 => {
                if p == Panel::Inbox {
                    self.tool_action(Action::Inbox(Command::Turn(if key == 0xff55 {
                        -1
                    } else {
                        1
                    })));
                } else if matches!(p, Panel::Files | Panel::Dashboard | Panel::Music) {
                    self.tool_action(if key == 0xff55 {
                        Action::Prev
                    } else {
                        Action::Next
                    });
                } else if p == Panel::Weather {
                    if key == 0xff55 {
                        h.weather.previous_page();
                    } else {
                        h.weather.next_page();
                    }
                } else {
                    h.page(p, if key == 0xff55 { -1 } else { 1 });
                }
            }
            0x66 if p == Panel::Files && state & 4 != 0 => self.tool_action(Action::FilterMenu),
            0x61 if p == Panel::Files && state & 4 != 0 => self.tool_action(Action::ToggleAll),
            0xffff if p == Panel::Files => {
                if !self.tools.shelf.selected.is_empty() {
                    self.tool_action(Action::RemoveSelected);
                } else if let Some(index) = index {
                    self.tool_action(Action::Remove(index));
                }
            }
            0x63 if p == Panel::Files && state & 4 != 0 => self.tool_action(Action::CopyPath),
            0x7a if p == Panel::Files && state & 4 != 0 => self.tool_action(Action::Undo),
            0x20 if p == Panel::Files => {
                let selected = if self.tools.shelf.preview.is_some() {
                    None
                } else {
                    index
                };
                self.tools.shelf.show_preview(selected);
            }
            0x20 if p == Panel::Dashboard
                && board.as_ref().is_some_and(|v| v.focus_button(i).is_some()) =>
            {
                self.toggle_running_focus()
            }
            0x20 if p == Panel::Music => self.clock_action("toggle"),
            0x6e | 0x70 | 0x6a | 0x6c if p == Panel::Music && !self.ui.dragging() => {
                if let Some(t) = self.ui.track(now()) {
                    let cmd = if key == 0x6e && t.can_next {
                        Some(Hit::Next)
                    } else if key == 0x70 && t.can_prev {
                        Some(Hit::Previous)
                    } else if matches!(key, 0x6a | 0x6c) && t.seekable() {
                        let shift = if key == 0x6a { -10. } else { 10. };
                        Some(Hit::Seek(
                            ((t.elapsed(now()) + shift) / t.length).clamp(0., 1.),
                        ))
                    } else {
                        None
                    };
                    if let Some(hit) = cmd {
                        self.act(
                            Press {
                                start: 0.,
                                start_y: 0.,
                                hit,
                                track: Some(t.clone()),
                            },
                            hit,
                        );
                    }
                }
            }
            0x5b | 0x5d if p == Panel::Music => {
                self.switch_source(if key == 0x5b { -1 } else { 1 })
            }
            0x61 if p == Panel::Music => self.switch_source(0),
            0x68 | 0x72 if p == Panel::Music => self.adjust_option(usize::from(key == 0x72)),
            0x2b | 0x2d if p == Panel::Music => self.adjust_option(if key == 0x2b { 3 } else { 2 }),
            0x73 if matches!(p, Panel::Music | Panel::Clipboard) => {
                self.tool_action(Action::Star(i))
            }
            0x66 if p == Panel::Clipboard && state & 4 != 0 => self.tool_action(Action::Button(0)),
            0xff0d | 0xff8d => {
                let action = match p {
                    Panel::Inbox => {
                        let Some(item) = inbox.as_ref().and_then(|v| v.items.get(i)) else {
                            return;
                        };
                        Action::Inbox(item.command)
                    }
                    Panel::Dashboard => board
                        .as_ref()
                        .and_then(|b| b.action(i))
                        .unwrap_or(Action::Settings),
                    Panel::Files if self.tools.shelf.preview.is_some() => Action::Button(9),
                    Panel::Files => match index {
                        Some(index) => Action::Tile(index),
                        None if self.tools.shelf.filter != Filter::All => {
                            Action::Filter(Filter::All)
                        }
                        None => return,
                    },
                    Panel::Focus | Panel::Weather => Action::Button(i),
                    Panel::Launcher => Action::Launch(i),
                    Panel::Usage => self
                        .tools
                        .usage
                        .overview_items()
                        .nth(i)
                        .map(|item| item.action())
                        .unwrap_or(Action::Settings),
                    Panel::Detail(_) => Action::Select(Panel::Usage),
                    _ => Action::Row(i),
                };
                self.tool_action(action);
            }
            _ => {}
        }
        self.describe();
        self.wake();
    }
}
unsafe extern "C" fn key(_: Ptr, key: u32, _: u32, state: u32, _: Ptr) -> i32 {
    let mut handled = false;
    with(|a| {
        if a.tools.hub.keyboard && a.ui.allowed && matches!(a.mode, Mode::Panel(_)) {
            a.key(key, state);
            handled = true;
        }
    });
    handled as i32
}
unsafe extern "C" fn scroll(_: Ptr, dx: f64, dy: f64, _: Ptr) -> i32 {
    with(|a| {
        if !a.ui.allowed
            || a.ui.dragging()
            || a.tools.arrange.drag.is_some()
            || a.ui.notice.is_some()
            || dx + dy == 0.
        {
            return;
        }
        let dir = if dx + dy > 0. { 1 } else { -1 };
        let pointer = a.pointer_coords();
        if let Some((x, y)) = pointer {
            if a.mode == Mode::Expanded
                && a.tools.hub.source_count > 1
                && matches!(
                    a.hit(x, y),
                    Some(Hit::Tool(Action::Source(_) | Action::Select(Panel::Music)))
                )
            {
                if now() - a.tools.hub.last_switch > 0.22 {
                    a.switch_source(dir);
                }
                return;
            }
            if a.mode == Mode::Panel(Panel::Music) && matches!(a.hit(x, y), Some(Hit::Volume(_))) {
                a.adjust_option(if dir > 0 { 2 } else { 3 });
                return;
            }
        }
        let card = pointer.and_then(|(x, y)| a.ui.motion.shape.card_at(x, y));
        if a.mode == Mode::Panel(Panel::Focus)
            && a.ui.motion.shape.layout == Layout::Vinyl
            && a.tools.hub.more_cursor.is_none()
            && pointer.is_some_and(|(x, y)| (x - 348.).hypot(y - 105.) <= 48.)
        {
            a.tools.hub.focus.adjust(-dir as i64);
            a.wake();
            return;
        }
        if let Some(card) = card {
            if card.part == Part::Focus || a.mode == Mode::Notice {
                return;
            }
            if card.part == Part::Music {
                a.adjust_option(if dir > 0 { 2 } else { 3 });
                return;
            }
        }
        match a.mode {
            Mode::Panel(p) => a.panel(Some(a.tools.hub.next(p, dir))),
            Mode::Expanded | Mode::Compact => a.adjust_option(if dir > 0 { 2 } else { 3 }),
            _ => {}
        }
    });
    1
}
pub(crate) unsafe fn install(area: Ptr) {
    unsafe {
        let keys = gtk_event_controller_key_new();
        connect(keys, c"key-pressed", key as *const (), NIL);
        gtk_widget_add_controller(area, keys);
        let wheel = gtk_event_controller_scroll_new(1 | 2 | 4);
        connect(wheel, c"scroll", scroll as *const (), NIL);
        gtk_widget_add_controller(area, wheel);
    }
}
