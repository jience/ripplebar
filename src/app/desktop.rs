use super::*;
use crate::{
    hub::{self, Entry, Theme},
    i18n::tr,
    usage,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn lines(s: &str) -> Vec<String> {
    s.lines()
        .filter(|s| !s.is_empty())
        .take(100)
        .map(str::to_owned)
        .collect()
}
fn persist_pins(tools: &Tools) {
    let paths: Vec<_> = tools
        .shelf
        .pinned
        .iter()
        .filter_map(|p| p.to_str())
        .filter(|s| !s.contains(['\n', '\r']))
        .collect();
    let _ = hub::save("pins", &paths.join("\n"));
}

struct Summon {
    open: Option<Panel>,
    keyboard: bool,
}

fn summon(ui: &Ui, tools: &Tools, pressed: bool, source: &str, data: &str) -> Option<Summon> {
    if !ui.allowed
        || tools.hub.sharing
        || ui.notice.is_some()
        || ui.indicator.is_some()
        || pressed
        || ui.dragging()
        || tools.shelf.dragging
        || tools.launcher.drag.is_some()
        || tools.arrange.drag.is_some()
        || !matches!(source, "keys" | "clock")
        || !data.is_empty()
    {
        return None;
    }
    Some(Summon {
        open: ui.panel.is_none().then(|| tools.hub.default_panel()),
        keyboard: source == "keys",
    })
}

impl App {
    pub(super) fn start_desktop(&mut self) {
        if self.options.standalone {
            unsafe {
                g_timeout_add(1000, second, NIL);
            }
            return;
        }
        let paths: Vec<PathBuf> = lines(&hub::read("pins"))
            .into_iter()
            .map(PathBuf::from)
            .collect();
        if !paths.is_empty() {
            self.tools.shelf.add(paths);
            self.tools.shelf.pinned = self.tools.shelf.paths.clone();
        }
        let h = &mut self.tools.hub;
        h.at = usage::now();
        h.favorites = lines(&hub::read("favorites"));
        h.last = Panel::parse(&hub::read("last-panel")).unwrap_or(Panel::Files);
        if let Some((d, total)) = hub::read("focus").split_once(' ') {
            h.focus.day = d.parse().unwrap_or(0);
            h.focus.total = total.parse::<u64>().unwrap_or(0).min(86400);
        }
        h.focus.tick(h.at);
        unsafe {
            g_timeout_add(1000, second, NIL);
        }
    }
    pub fn configure_hub(
        &mut self,
        opt: impl Fn(&str) -> String,
        flag: impl Fn(&str) -> bool,
        num: impl Fn(&str, f64) -> f64,
    ) {
        if self.tools.arrange.drag.is_some() {
            self.tools.cancel_card();
            self.press = None;
        }
        let h = &mut self.tools.hub;
        let theme = Theme::parse(&opt("theme"));
        h.style.theme = theme;
        h.style.accent = hub::Accent::parse(&opt("accent"));
        h.style.spectrum_enabled = flag("spectrum");
        if !h.style.spectrum_enabled {
            self.spectrum.stop();
            h.style.spectrum = None;
        }
        h.style.spectrum_style = opt("spectrumStyle");
        h.style.liquid_tone = opt("liquidTone");
        h.style.duet = flag("duet");
        h.style.lite = flag("lightMotion");
        h.style.spinning = flag("spinCover");
        h.style.speed = num("motionSpeed", 1.).clamp(0.5, 2.);
        h.style.profile = MotionProfile::parse(&opt("motionProfile"));
        self.ui.motion.speed = h.style.speed;
        self.ui.motion.profile = h.style.profile;
        self.ui.motion.fluid = flag("fluidSplit");
        h.home = opt("home");
        h.idle = opt("idle");
        h.dashboard.configure(flag("dashboardSmart"), &num);
        h.dashboard
            .set_layout(&opt("dashboardLayout"), &opt("dashboardFeatured"));
        let mut tabs: Vec<_> = hub::RANK_ORDER
            .into_iter()
            .filter(|p| num(&format!("{}Rank", p.key()), 1.) > 0.)
            .collect();
        tabs.sort_by_key(|p| num(&format!("{}Rank", p.key()), 1.) as u32);
        if tabs.is_empty() {
            tabs.push(Panel::Files);
        }
        if h.tabs != tabs {
            h.tabs = tabs;
            h.more_cursor = None;
        }
        h.focus.configure(
            (num("workMinutes", 25.).clamp(1., 180.) * 60.) as u64,
            (num("breakMinutes", 5.).clamp(1., 60.) * 60.) as u64,
        );
        h.focus.quiet = !flag("focusSound");
        h.focus.dnd = flag("focusQuiet");
        h.clip_enabled = flag("clipboard");
        h.history_enabled = flag("history");
        h.history_age = num("historyMinutes", 30.).clamp(1., 120.) as u64 * 60;
        self.chat.duration = Some(num("noticeSeconds", 10.).clamp(2., 30.));
        let was_private = h.privacy;
        h.privacy = flag("privacy");
        if h.privacy {
            self.tools.shelf.hide_drop();
            crate::transfer::hide_preview();
        }
        h.reminders.lights = flag("unreadLight") && flag("banners");
        if !h.reminders.lights {
            h.reminders.clear();
        }
        for c in chat::CLIENTS {
            if self.chat.hidden[c as usize] {
                h.reminders.clear_one(c);
            }
        }
        if h.privacy && !was_private {
            h.reminders.protect();
            if let Some(n) = self
                .ui
                .notice
                .as_mut()
                .filter(|n| n.serial == crate::reminders::REPLAY)
            {
                crate::reminders::hide(n);
                self.icon = None;
            }
        }
        h.calendar = flag("calendar");
        h.weather.configure(
            flag("weatherEnabled") && h.tabs.contains(&Panel::Weather),
            opt("weatherUnit") == "f",
        );
        h.weather.motion = flag("weatherMotion");
        h.weather_cities = num("weatherCityCount", 0.).clamp(0., 5.) as usize;
        h.rain_threshold = (flag("banners")
            && flag("weatherRain")
            && flag("weatherEnabled")
            && h.tabs.contains(&Panel::Weather))
        .then(|| num("weatherRainThreshold", 70.).clamp(10., 100.) as u8);
        if (h.privacy || h.rain_threshold.is_none())
            && matches!(h.toast, Some((_, _, Panel::Weather, _)))
        {
            h.toast = None;
        }
        h.agenda_lead = num("eventMinutes", 5.).clamp(1., 60.) as u64 * 60;
        h.progress = flag("progress");
        h.remaining = flag("aiRemaining");
        h.lyrics_on = flag("lyrics");
        if !h.lyrics_on {
            h.lyrics.clear();
            h.song.clear();
        }
        if !h.history_enabled || h.privacy {
            h.inbox.clear();
        }
        if !h.clip_enabled {
            h.clips.clear();
            h.images.clear();
            h.query.clear();
        }
        if !h.calendar {
            h.agenda.clear();
        }
        if !h.progress {
            h.transfers.clear();
        }
        if !h.keyboard {
            h.editing = false;
        }
        self.tools.usage.hide_empty = flag("aiHideEmpty");
        if !h.tabs.contains(&Panel::Usage) {
            self.ui.ai_alert = None;
        }
        bus::desktop(
            self.conn,
            "quiet",
            if h.focus.dnd && h.focus.running && !h.focus.on_break {
                "on"
            } else {
                "off"
            },
        );
        if self.ui.panel == Some(Panel::Inbox) && (h.privacy || !h.history_enabled) {
            self.reset_description();
        }
        self.update_light();
    }
    // GTK holds its own copy of the accessible label even when the drawing
    // area is empty. Release the old message along with the underlying data.
    pub(super) fn reset_description(&self) {
        unsafe {
            gtk_accessible_update_property(self.area, 4, c"RippleBar".as_ptr(), -1i32);
        }
    }
    pub(super) fn finish_keyboard(&mut self) {
        if self.tools.hub.keyboard || self.ui.panel == Some(Panel::Inbox) {
            self.reset_description();
        }
        if self.tools.hub.keyboard {
            self.tools.hub.keyboard = false;
            self.tools.hub.editing = false;
            unsafe {
                gtk_widget_set_focusable(self.area, 0);
            }
            bus::desktop(self.conn, "keys", "off");
        }
    }
    fn keyboard(&mut self) {
        self.tools.hub.keyboard = true;
        unsafe {
            gtk_widget_set_focusable(self.area, 1);
            gtk_widget_grab_focus(self.area);
        }
        bus::desktop(self.conn, "keys", "on");
        self.describe();
    }
    pub(super) fn describe(&self) {
        let Some(p) = self.ui.panel else {
            return;
        };
        let h = &self.tools.hub;
        let i = h.cursor;
        let item = if let Some(slot) = h.more_cursor {
            h.overflow()
                .get(slot)
                .map(|tool| format!("{} · {}", tr("更多"), tool.title()))
        } else {
            match p {
                Panel::Files if self.tools.shelf.filter_menu => {
                    let shelf = &self.tools.shelf;
                    Some(
                        crate::tools::Filter::ALL
                            .get(shelf.filter_cursor)
                            .map_or_else(
                                || shelf.toggle_label().to_owned(),
                                |f| {
                                    format!(
                                        "{} · {} {}",
                                        tr("文件分类"),
                                        f.label(),
                                        shelf.filter_count(*f)
                                    )
                                },
                            ),
                    )
                }
                Panel::Files => self
                    .tools
                    .shelf
                    .file_index(i)
                    .and_then(|index| self.tools.shelf.paths.get(index))
                    .and_then(|s| s.file_name())
                    .map(|s| s.to_string_lossy().into_owned()),
                Panel::Usage => self
                    .tools
                    .usage
                    .overview_items()
                    .nth(i)
                    .map(|item| self.tools.usage.describe(item, h.remaining)),
                Panel::Detail(i) => Some(
                    self.tools
                        .usage
                        .describe(usage::OverviewItem::Provider(i), false),
                ),
                Panel::Focus => h.labels(p).get(i).map(|s| s.to_string()),
                Panel::Inbox => h.inbox_view().description(i),
                Panel::Music => h
                    .row(p, i)
                    .map(|row| format!("{} · {}", row.sub, row.title)),
                Panel::Dashboard => {
                    let board = self.tools.dashboard();
                    if let Some((status, _)) = self.tools.arrange.feedback {
                        Some(tr(status).to_string())
                    } else {
                        match board.action(i) {
                            Some(Action::Select(p)) => {
                                let m = self.tools.metric(p);
                                Some(format!("{} · {} · {}", m.title, m.value, m.note))
                            }
                            Some(Action::Next) => Some(tr("切换分组").into()),
                            _ => Some(tr("设置").into()),
                        }
                    }
                }
                Panel::Weather => Some(format!(
                    "{} · {}",
                    h.weather.summary(),
                    h.labels(p)[i.min(h.action_count(p) - 1)]
                )),
                Panel::Launcher => self.tools.launcher.entries.get(i).map(|e| e.name.clone()),
                _ => h.row(p, i).map(|r| r.title.clone()),
            }
        };
        let label = string(&format!(
            "RippleBar · {} · {}",
            p.title(),
            item.unwrap_or_default()
        ));
        unsafe {
            gtk_accessible_update_property(self.area, 4, label.as_ptr(), -1i32);
        }
    }
    pub(super) fn navigate(&mut self, p: Option<Panel>) {
        self.tools.launcher.drag = None;
        if p.is_none() {
            self.finish_keyboard();
        } else if self.ui.panel == Some(Panel::Inbox) {
            self.reset_description();
        }
        self.tools.shelf.show_preview(None);
        self.tools.shelf.filter_menu = false;
        let h = &mut self.tools.hub;
        h.more_cursor = None;
        h.style.direction = if self.ui.panel.is_some() {
            if self
                .ui
                .panel
                .and_then(|a| h.tabs.iter().position(|t| t == &a))
                > p.and_then(|a| h.tabs.iter().position(|t| t == &a))
            {
                -1.
            } else {
                1.
            }
        } else {
            0.
        };
        h.toast = None;
        h.flash.clear();
        h.query.clear();
        h.editing = false;
        h.cursor = 0;
        h.dashboard.page = 0;
        h.weather.page = 0;
        h.inbox.reset();
        h.clips.page = 0;
        if let Some(p) = p {
            h.last = if matches!(p, Panel::Detail(_)) {
                Panel::Usage
            } else {
                p
            };
            bus::desktop(self.conn, "panel", p.key());
            if h.home == "last" && !self.options.standalone {
                let _ = hub::save("last-panel", h.last.key());
            }
        } else {
            bus::desktop(self.conn, "panel", "");
        }
        self.refresh_content(p);
    }
    pub fn refresh_sources(&mut self) {
        let current = self.ui.track(now()).map(|t| t.owner.as_str());
        let sources = self.ui.players.sources(&self.media.peers);
        let h = &mut self.tools.hub;
        h.source_count = if self.ui.demo.is_some() {
            0
        } else {
            sources.len()
        };
        h.manual_source = self.ui.players.chosen.is_some() && self.ui.demo.is_none();
        let name = sources
            .iter()
            .find(|(_, t)| Some(t.owner.as_str()) == current)
            .map_or("", |(name, _)| *name);
        if h.source_name != name {
            h.source_name = name.into();
            h.flash.clear();
        }
        if self.ui.panel != Some(Panel::Music) && self.mode != Mode::Panel(Panel::Music) {
            return;
        }
        self.populate_sources();
    }

    fn populate_sources(&mut self) {
        let h = &mut self.tools.hub;
        let selected = h
            .keyboard
            .then(|| h.row(Panel::Music, h.cursor).map(|e| e.id.clone()))
            .flatten();
        h.media.entries.clear();
        if self.ui.demo.is_none() {
            for (label, t) in self.ui.players.sources(&self.media.peers) {
                let title = if t.title.is_empty() { label } else { &t.title };
                let mut entry = Entry::new(&t.owner, title, label, 0);
                entry.starred = h.favorites.contains(&song_id(t));
                h.media.entries.push(entry);
            }
        }
        if let Some(pos) =
            selected.and_then(|id| h.rows(Panel::Music).iter().position(|e| e.id == id))
        {
            h.cursor = pos % 3;
            h.media.page = pos / 3;
        }
        h.page(Panel::Music, 0);
    }

    fn refresh_content(&mut self, p: Option<Panel>) {
        match p {
            Some(Panel::Music) => self.populate_sources(),
            Some(Panel::Files) => {
                let s = &self.tools.shelf;
                let thumbs = &mut self.tools.hub.thumb;
                thumbs.retain(|p, _| s.paths.contains(p));
                for index in s
                    .visible()
                    .into_iter()
                    .skip(s.page * crate::tools::PAGE)
                    .take(crate::tools::PAGE)
                {
                    let path = &s.paths[index];
                    if thumbs.contains_key(path) {
                        continue;
                    }
                    let ext = path
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_lowercase();
                    if matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "bmp") {
                        if let Some(pic) = path
                            .to_str()
                            .and_then(|v| art::bytes(v, false))
                            .and_then(|bytes| Art::decode(&bytes))
                        {
                            thumbs.insert(path.clone(), pic);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    // Edge hover can reveal any home tool, including ones populated on demand.
    // Avoid navigate(): a preview must not change the saved last panel or focus.
    pub(super) fn refresh_edge_panel(&mut self, mode: Mode) {
        if self.ui.panel.is_some() || self.mode == mode {
            return;
        }
        // A hover preview starts on its overview the next time it opens.
        match self.mode {
            Mode::Panel(Panel::Weather) => self.tools.hub.weather.page = 0,
            Mode::Panel(Panel::Dashboard) => self.tools.hub.dashboard.page = 0,
            _ => {}
        }
        if self.tools.hub.style.hover_panel
            && matches!(self.mode, Mode::Panel(Panel::Devices | Panel::Launcher))
        {
            bus::desktop(self.conn, "panel", "");
        }
        if mode == Mode::Panel(Panel::Dashboard) && self.tools.hub.dashboard_enabled(Panel::Usage) {
            self.refresh_usage(false);
        }
        if !self.ui.clock.from_edge {
            return;
        }
        if let Mode::Panel(p) = mode {
            match p {
                Panel::Usage => self.refresh_usage(false),
                Panel::Devices | Panel::Launcher => bus::desktop(self.conn, "panel", p.key()),
                _ => self.refresh_content(Some(p)),
            }
        }
    }
    pub(super) fn prepare_desktop(&mut self, at: f64) {
        self.tools
            .sync_dashboard_sources(self.ui.track(at).is_some());
        let h = &mut self.tools.hub;
        self.ui.live = None;
        if h.toast.as_ref().is_some_and(|v| v.3 <= at) {
            h.toast = None;
        }
        self.ui.toast = h.toast.as_ref().map(|v| v.2);
        if let Some(t) = self.ui.track(at) {
            if self
                .last_track
                .as_ref()
                .is_none_or(|old| old.owner != t.owner || old.id != t.id || old.art != t.art)
            {
                h.style.cover_at = at;
            }
            if h.lyrics_on
                && !h.sharing
                && !t.title.is_empty()
                && (h.song != t.title
                    || self.last_track.as_ref().is_none_or(|prev| {
                        prev.owner != t.owner || prev.artist != t.artist || prev.id != t.id
                    }))
            {
                h.song = t.title.clone();
                h.lyrics = if self.ui.demo.is_some() {
                    Vec::new()
                } else {
                    let base = std::env::var_os("XDG_CONFIG_HOME")
                        .map(PathBuf::from)
                        .filter(|p| p.is_absolute())
                        .or_else(|| {
                            std::env::var_os("HOME").map(|h| Path::new(&h).join(".config"))
                        });
                    base.and_then(|b| read_lrc(&b.join("island/lyrics"), t))
                        .map(|raw| hub::parse_lrc(&raw))
                        .unwrap_or_default()
                };
            } else if h.sharing || t.title.is_empty() {
                h.lyrics.clear();
                h.song.clear();
            }
        } else {
            h.lyrics.clear();
            h.song.clear();
        }
        let has_ai = self
            .tools
            .usage
            .visible()
            .any(|i| self.tools.usage.valid(i).is_some());
        let agenda = h.calendar && h.agenda.entries.iter().any(|e| e.at >= h.at);
        let weather = !h.sharing && h.weather.report.is_some();
        let pending = h.progress
            && h.transfers
                .entries
                .iter()
                .any(|r| r.progress.is_none_or(|p| p < 1.));
        let selected = match h.idle.as_str() {
            "dashboard" => (!h
                .dashboard_items(self.tools.shelf.paths.len(), has_ai)
                .is_empty())
            .then_some(Panel::Dashboard),
            "focus" => h.focus.started.then_some(Panel::Focus),
            "agenda" => agenda.then_some(Panel::Agenda),
            "weather" => weather.then_some(Panel::Weather),
            "transfers" => pending.then_some(Panel::Transfers),
            "mix" => {
                let active = [
                    (Panel::Focus, h.focus.started),
                    (Panel::Agenda, agenda),
                    (Panel::Weather, weather),
                    (Panel::Transfers, pending),
                    (Panel::Monitor, true),
                    (Panel::Usage, has_ai),
                ];
                let mut choices = active
                    .iter()
                    .filter(|(p, yes)| *yes && h.tabs.contains(p))
                    .map(|(p, _)| *p);
                let count = choices.clone().count().max(1);
                choices.nth(h.rotate as usize % count)
            }
            "auto" | "" => {
                if h.focus.started {
                    Some(Panel::Focus)
                } else {
                    None
                }
            }
            _ => None,
        };
        let legacy = matches!(h.idle.as_str(), "" | "auto");
        self.ui.ai_summary = has_ai
            && h.tabs.contains(&Panel::Usage)
            && ((legacy && self.tools.usage.summary)
                || h.idle == "ai"
                || selected == Some(Panel::Usage));
        self.ui.live = selected.filter(|p| *p != Panel::Usage && *p != Panel::Monitor);
        self.ui.prefs.idle_monitor = (legacy && self.tools.usage.system_summary)
            || h.idle == "monitor"
            || selected == Some(Panel::Monitor);
    }
    pub(super) fn focus_changed(&mut self) {
        let f = &self.tools.hub.focus;
        let _ = hub::save("focus", &format!("{} {}", f.day, f.total));
        bus::desktop(
            self.conn,
            "quiet",
            if f.dnd && f.running && !f.on_break {
                "on"
            } else {
                "off"
            },
        );
    }
    fn on_second(&mut self) {
        if self.options.standalone {
            self.reminder_tick(usage::now());
            if self.tools.hub.toast.is_some() {
                self.wake();
            }
            return;
        }
        self.send_progress();
        let at = usage::now();
        self.reminder_tick(at);
        let layout_feedback = self.tools.expire_layout_message(now());
        let h = &mut self.tools.hub;
        h.at = at;
        let done = h.focus.tick(at);
        let expired = h.inbox.expire(at, h.history_age);
        let mut redraw = h.weather.expire(at)
            || layout_feedback
            || (at % 60 == 0
                && matches!(
                    self.mode,
                    Mode::Panel(Panel::Weather | Panel::Dashboard) | Mode::Live(Panel::Dashboard)
                ))
            || h.deadline > 0
                && matches!(
                    self.mode,
                    Mode::Panel(Panel::Dashboard) | Mode::Live(Panel::Dashboard)
                )
            || matches!(self.ui.motion.shape.layout, Layout::Pair(_))
            || matches!(self.mode, Mode::Expanded | Mode::Compact)
                && self.ui.motion.shape.h > 0.
                && (!self.animate || !self.ui.prefs.animate || h.style.lite)
                && self.ui.track(now()).is_some_and(|t| t.playing)
            || self.ui.ai_alert.is_some()
            || h.focus.running
            || h.toast.is_some()
            || matches!(
                self.mode,
                Mode::Panel(
                    Panel::Agenda | Panel::Music | Panel::Focus | Panel::Inbox | Panel::Transfers
                )
            );
        if h.idle == "mix" && at % 10 == 0 && !self.ui.hovering && !self.ui.clock.active() {
            h.rotate = h.rotate.wrapping_add(1);
            redraw = true;
        }
        if let Some(e) = h
            .agenda
            .entries
            .iter_mut()
            .find(|e| !e.starred && e.at >= at && e.at - at <= h.agenda_lead)
        {
            e.starred = true;
            let title = e.title.clone();
            if self.ui.allowed && !h.sharing && chat::global_banners() {
                h.hint(tr("日程"), &title, Panel::Agenda, now());
                redraw = true;
            }
        }
        if h.deadline > 0 && h.deadline <= at {
            h.deadline = 0;
            h.hint(tr("日程"), tr("提醒时间到了"), Panel::Agenda, now());
            redraw = true;
        }
        if done {
            let title = if h.focus.on_break {
                tr("专注完成")
            } else {
                tr("休息结束")
            };
            h.hint(title, &hub::clock(h.focus.seconds), Panel::Focus, now());
            if !h.focus.quiet && self.ui.allowed {
                bus::desktop(self.conn, "sound", "");
            }
            redraw = true;
        }
        if done {
            self.focus_changed();
        } else if h.focus.running && at % 30 == 0 {
            let _ = hub::save("focus", &format!("{} {}", h.focus.day, h.focus.total));
        }
        if expired && self.ui.panel == Some(Panel::Inbox) {
            self.reset_description();
        }
        if redraw {
            self.wake();
        }
    }
    pub fn launcher_progress(&mut self, raw: &str, visible: bool, value: f64) {
        if !self.tools.hub.progress || self.tools.hub.sharing || !self.ui.allowed || raw.len() > 180
        {
            return;
        }
        let id = raw.strip_prefix("application://").unwrap_or(raw);
        let label = id.trim_end_matches(".desktop");
        if visible && value < 0. {
            return;
        }
        let mut row = Entry::new(id, label, tr("传输"), usage::now());
        if !visible {
            self.tools.hub.transfers.remove(id);
            self.wake();
            return;
        }
        row.progress = Some(value.clamp(0., 1.));
        self.tools.hub.transfers.update(row);
        self.wake();
    }
    pub fn desktop_event(&mut self, kind: &str, id: &str, data: &str) {
        let at = usage::now();
        let h = &mut self.tools.hub;
        match kind {
            "dashboard-saved"
                if self.ui.allowed && !h.sharing && self.mode == Mode::Panel(Panel::Dashboard) =>
            {
                self.tools.layout_saved(id, now());
                if self.tools.hub.keyboard {
                    self.describe();
                }
            }
            "guide" => {
                self.guide_origin =
                    (id == "watch" && self.ui.allowed && !h.sharing).then_some(self.mode);
                return;
            }
            "edge" => match id {
                "enter" | "summon"
                    if !h.sharing
                        && self.press.is_none()
                        && !self.tools.shelf.dragging
                        && self.tools.launcher.drag.is_none()
                        && self.tools.arrange.drag.is_none() =>
                {
                    let Ok(dx) = data.parse::<f64>() else { return };
                    let animate = self.animate && !h.style.lite;
                    if id == "summon" {
                        self.ui.summon_edge(dx, now(), animate);
                    } else {
                        self.ui.edge_hover(true, dx, now(), animate);
                    }
                }
                "leave" => self.ui.edge_hover(false, 0., now(), false),
                "cancel" => self.ui.clock.cancel_edge(),
                _ => return,
            },
            "weather" if !h.sharing => {
                h.weather.update(id, data, at);
                if h.weather.report.is_none() && matches!(h.toast, Some((_, _, Panel::Weather, _)))
                {
                    h.toast = None;
                }
            }
            "forecast" if !h.sharing => h.weather.forecast(id, data),
            "rain"
                if !h.sharing
                    && h.rain_threshold.is_some()
                    && self.ui.allowed
                    && h.toast.is_none()
                    && self.ui.panel.is_none()
                    && !matches!(self.mode, Mode::Panel(_))
                    && self.ui.notice.is_none()
                    && self.ui.indicator.is_none()
                    && self.ui.ai_alert.is_none()
                    && !h.privacy
                    && chat::global_banners() =>
            {
                if let (Some(r), Ok(p)) = (&h.weather.report, data.parse::<u8>()) {
                    if r.city == id
                        && h.rain_threshold.is_some_and(|min| (min..=100).contains(&p))
                        && h.weather.status == crate::weather::Status::Ok
                    {
                        let stamp = r.fetched.to_string();
                        h.hint(
                            tr("未来一小时可能降雨"),
                            &format!("{id} · {p}%"),
                            Panel::Weather,
                            now(),
                        );
                        bus::desktop(self.conn, "rain-accepted", &stamp);
                    }
                }
            }
            "audio-suspended" => {
                self.audio_blocked = id == "1";
                if self.audio_blocked {
                    self.spectrum.stop();
                    h.style.spectrum = None;
                }
            }
            "chat-unread" | "chat-source" if !h.sharing => {
                if let Some(c) = Client::from_id(id) {
                    if let Some(n) = self
                        .ui
                        .notice
                        .as_ref()
                        .filter(|n| data.parse::<u32>() == Ok(n.serial))
                    {
                        self.native_chat = Some((n.serial, c));
                        self.chat.dismiss(c, now());
                        if kind == "chat-unread" {
                            self.mark_unread(c, 0);
                        }
                    }
                }
            }
            "launcher-clear" => {
                self.tools.launcher.clear();
                if self.mode == Mode::Panel(Panel::Launcher) {
                    h.cursor = 0;
                    self.press = None;
                }
            }
            "launcher-item" => {
                self.tools
                    .launcher
                    .add(unsafe { gtk_widget_get_display(self.area) }, id, data)
            }
            "audio-output" => {
                self.spectrum.stop();
                h.style.spectrum = None;
            }
            "usage-ready" if self.ui.allowed => {
                self.refresh_usage(true);
                self.wake();
                return;
            }
            "summon" => {
                let Some(request) = summon(&self.ui, &self.tools, self.press.is_some(), id, data)
                else {
                    return;
                };
                // Shell has already repositioned the window. Navigating again
                // would discard the current page, search text and file preview.
                if let Some(panel) = request.open {
                    self.panel(Some(panel));
                }
                if request.keyboard {
                    self.keyboard();
                }
            }
            "keys" if self.ui.allowed => {
                if self.ui.panel.is_some() {
                    self.panel(None);
                } else {
                    let p = h.default_panel();
                    self.panel(Some(p));
                    self.keyboard();
                }
            }
            "blur" => self.finish_keyboard(),
            "lock" => {
                self.tools.shelf.hide_drop();
                crate::transfer::hide_preview();
                h.purge();
                h.reminders.protect();
                self.update_light();
                self.tools.hub.transfers.clear();
                self.tools.hub.agenda.clear();
                self.tools.hub.toast = None;
                self.panel(None);
            }
            "sharing" => {
                h.sharing = id == "1";
                if h.sharing {
                    self.tools.shelf.hide_drop();
                    crate::transfer::hide_preview();
                    h.purge();
                    h.reminders.protect();
                    h.transfers.clear();
                    h.toast = None;
                    if let Some(n) = self
                        .ui
                        .notice
                        .as_mut()
                        .filter(|n| n.serial == crate::reminders::REPLAY)
                    {
                        crate::reminders::hide(n);
                        self.icon = None;
                    }
                    self.update_light();
                    self.panel(None);
                }
            }
            "files" if self.ui.allowed => self.panel(Some(Panel::Files)),
            "shot" if self.ui.allowed && !h.sharing => {
                if self.tools.shelf.add(vec![PathBuf::from(data)]) {
                    h.style.added = now();
                    self.panel(Some(Panel::Files));
                }
            }
            "clip" | "image" if h.clip_enabled && !h.sharing && self.ui.allowed => {
                if kind == "image" {
                    if data.len() > 2_900_000 {
                        return;
                    }
                    let mut n = 0;
                    unsafe {
                        let raw = g_base64_decode(string(data).as_ptr(), &mut n);
                        if raw.is_null() {
                            return;
                        }
                        let pic = Art::decode(std::slice::from_raw_parts(raw, n));
                        g_free(raw.cast());
                        if let Some(pic) = pic {
                            h.images.insert(id.into(), pic);
                        } else {
                            return;
                        }
                    }
                }
                h.clips.update(Entry::new(
                    id,
                    if kind == "image" { tr("图片") } else { data },
                    "",
                    at,
                ));
            }
            "forget" => {
                h.clips.remove(id);
                h.images.remove(id);
                h.page(Panel::Clipboard, 0);
            }
            "purge" => {
                h.clips.clear();
                h.images.clear();
                h.query.clear();
            }
            "notice-app" => h.record_app(id, data, at),
            // Preserve the previous Shell protocol during an in-place upgrade.
            "notice" => h.record("", "", id, data, at, false),
            "device" => {
                let (title, sub) = data.split_once('\n').unwrap_or((data, ""));
                h.devices.update(Entry::new(id, title, sub, at));
            }
            "device-remove" => h.devices.remove(id),
            "event" if h.calendar && !h.sharing => {
                if let Some((when, label)) = data.split_once('\n') {
                    if let Ok(time) = when.parse::<u64>() {
                        h.agenda.update(Entry::new(id, label, "", time));
                        h.agenda.entries.sort_by_key(|e| e.at);
                    }
                }
            }
            "event-remove" => h.agenda.remove(id),
            "event-clear" => h.agenda.clear(),
            "transfer" if h.progress && !h.sharing => {
                let mut fields = data.splitn(3, '\n');
                let p = fields
                    .next()
                    .and_then(|n| n.parse::<f64>().ok())
                    .filter(|n| n.is_finite() && (0. ..=1.).contains(n));
                let mut row = Entry::new(
                    id,
                    fields.next().unwrap_or_default(),
                    fields.next().unwrap_or_default(),
                    at,
                );
                row.progress = p;
                if p == Some(1.) && self.ui.allowed && !h.sharing && chat::global_banners() {
                    h.hint(tr("传输完成"), &row.title, Panel::Transfers, now());
                }
                h.transfers.update(row);
            }
            "transfer-remove" => h.transfers.remove(id),
            "message" => {
                h.hint(id, data, Panel::Devices, now());
            }
            _ => return,
        }
        self.wake();
    }
}
fn song_id(t: &Track) -> String {
    format!("{} — {}", t.artist, t.title).replace(['\r', '\n'], " ")
}

// Prefer an artist-qualified file for titles shared by several recordings.
// No remote retrieval, shell expansion or traversal through a title.
fn read_lrc(dir: &Path, track: &Track) -> Option<String> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    const MAX: u64 = 256 * 1024;
    let filename = |name: &str| {
        if name.trim().is_empty() || name.contains(['/', '\0']) || name.len() > 251 {
            return None;
        }
        let path = dir.join(format!("{name}.lrc"));
        let meta = path.symlink_metadata().ok()?;
        if !meta.is_file() || meta.len() > MAX {
            return None;
        }
        // Linux O_NOFOLLOW and O_NONBLOCK also protect against a file swap.
        let file = fs::OpenOptions::new()
            .read(true)
            .custom_flags(0o400000 | 0o4000)
            .open(path)
            .ok()?;
        if !file.metadata().ok()?.is_file() {
            return None;
        }
        let mut raw = String::new();
        file.take(MAX + 1).read_to_string(&mut raw).ok()?;
        (raw.len() as u64 <= MAX).then_some(raw)
    };
    if !track.artist.trim().is_empty() {
        if let Some(raw) = filename(&format!("{} - {}", track.artist, track.title)) {
            return Some(raw);
        }
    }
    filename(&track.title)
}
unsafe extern "C" fn second(_: Ptr) -> i32 {
    let mut running = false;
    with(|a| {
        running = true;
        a.on_second();
    });
    running as i32
}
mod input;
#[cfg(test)]
mod playback_tests;
#[cfg(test)]
mod summon_tests;
pub(super) use input::install;
