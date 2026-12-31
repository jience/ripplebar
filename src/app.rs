use crate::{
    Options,
    art::{self, Art},
    bus::{self, Media},
    chat::{self, Client, Event, Hint},
    draw::View,
    model::*,
    native::*,
    tools::{Action, Panel, Tools},
};
use std::{
    cell::RefCell,
    ffi::CStr,
    sync::mpsc::{self, Receiver, Sender},
};
mod desktop;
mod events;
mod regions;
mod reminders;
mod schedule;
mod startup;
pub use startup::launch;

thread_local! {
    static STATE:RefCell<Option<App>> = const {RefCell::new(None)};
}
pub fn with(f: impl FnOnce(&mut App)) {
    STATE.with_borrow_mut(|s| {
        if let Some(app) = s {
            f(app);
        }
    });
}
pub fn now() -> f64 {
    (unsafe { g_get_monotonic_time() }) as f64 / 1e6
}

struct Press {
    start: f64,
    start_y: f64,
    hit: Hit,
    track: Option<Track>,
}
impl Press {
    fn matches(&self, t: &Track) -> bool {
        // Some players reuse the same object path between songs. Never
        // submit a scrub from a different timeline, even on that player.
        self.track.as_ref().is_some_and(|prev| {
            prev.owner == t.owner
                && prev.id == t.id
                && prev.title == t.title
                && prev.artist == t.artist
                && (!matches!(self.hit, Hit::Seek(_)) || prev.length == t.length && t.seekable())
                && (self.hit != Hit::Toggle || prev.playing == t.playing)
        })
    }
}
struct Covers {
    url: String,
    image: Option<Art>,
    tasks: Sender<CoverRequest>,
    pending: Option<Receiver<Option<Vec<u8>>>>,
}
struct CoverRequest {
    uri: String,
    reply: Sender<Option<Vec<u8>>>,
}
impl Covers {
    fn new(online: bool) -> Self {
        let (tasks, jobs) = mpsc::channel::<CoverRequest>();
        std::thread::spawn(move || {
            while let Ok(mut job) = jobs.recv() {
                // Drop superseded covers before doing disk or network I/O.
                for newer in jobs.try_iter() {
                    job = newer;
                }
                let data = art::bytes(&job.uri, online);
                if job.reply.send(data).is_ok() {
                    // Attach a one-shot source to the default main context.
                    // Only the GTK thread decodes images and touches App.
                    unsafe { g_timeout_add(0, cover_ready, NIL) };
                }
            }
        });
        Self {
            url: String::new(),
            image: None,
            tasks,
            pending: None,
        }
    }
    fn request(&mut self, url: &str) {
        if self.url == url {
            return;
        }
        self.url = url.to_owned();
        // An abandoned request drops its bytes even if the same URI is
        // requested again before the old download finishes.
        self.pending = None;
        if url == "demo" {
            self.image = Art::demo();
            return;
        }
        if url.is_empty() {
            self.image = None;
            return;
        }
        let (reply, pending) = mpsc::channel();
        let job = CoverRequest {
            uri: url.to_owned(),
            reply,
        };
        if self.tasks.send(job).is_ok() {
            self.pending = Some(pending);
        }
    }

    fn apply(&mut self, previous: &mut Option<Art>) -> bool {
        let Some(bytes) = self.pending.as_ref().and_then(|rx| rx.try_recv().ok()) else {
            return false;
        };
        self.pending = None;
        *previous = self.image.take();
        self.image = bytes.as_deref().and_then(Art::album);
        true
    }
}

unsafe extern "C" fn cover_ready(_: Ptr) -> i32 {
    with(|a| {
        if a.cover.apply(&mut a.tools.hub.style.previous_cover) {
            a.header = None;
            a.tools.hub.style.cover_at = now();
            a.wake();
        }
    });
    0
}

pub struct App {
    pub ui: Ui,
    pub chat: chat::Inbox,
    chat_timer: u32,
    pub conn: Ptr,
    pub media: Media,
    options: Options,
    window: Ptr,
    pub area: Ptr,
    pub tools: Tools,
    monitor_timer: u32,
    usage_timer: u32,
    glow_timer: u32,
    wake_timer: schedule::WakeTimer,
    cover: Covers,
    icon: Option<Art>,
    pub mode: Mode,
    animate: bool,
    ticking: bool,
    pointer: Option<(f64, f64)>,
    surface: Surface,
    press: Option<Press>,
    last_track: Option<Track>,
    region: regions::InputRegion,
    spectrum: crate::spectrum::Spectrum,
    audio_blocked: bool,
    sent_light: Option<Client>,
    native_chat: Option<(u32, Client)>,
    ack: Option<u32>,
    indicator_ack: Option<u32>,
    indicator_timer: u32,
    guide_origin: Option<Mode>,
    connected: bool,
    header: Option<(&'static str, String)>,
}

impl App {
    fn over_notification(&self) -> bool {
        self.mode == Mode::Notice
            && self.pointer_coords().is_some_and(|(x, y)| {
                matches!(
                    self.hit(x, y),
                    Some(Hit::Open(_) | Hit::Tool(Action::Later(..)))
                )
            })
    }
    pub fn clock_hover(&mut self, inside: bool, dx: f64) {
        self.ui.clock_hover(
            inside,
            dx,
            now(),
            self.animate && !self.tools.hub.style.lite,
        );
        self.wake();
    }
    pub fn clock_action(&mut self, action: &str) {
        if !self.ui.allowed || self.ui.notice.is_some() || self.ui.indicator.is_some() {
            return;
        }
        match action {
            "raise" => {
                if self.ui.demo.is_none() {
                    if let Some(t) = self.ui.track(now()) {
                        bus::raise_player(self.conn, &t.owner);
                    }
                }
            }
            "toggle" if !self.ui.dragging() => {
                if let Some(t) = self.ui.track(now()).filter(|t| t.can_pause) {
                    let p = Press {
                        start: CX,
                        start_y: 0.,
                        hit: Hit::Toggle,
                        track: Some(t.clone()),
                    };
                    self.act(p, Hit::Toggle);
                }
            }
            "tools" => self.panel(if self.ui.panel.is_some() {
                None
            } else {
                Some(self.tools.hub.default_panel())
            }),
            "files" => self.panel(Some(Panel::Files)),
            "inbox" => self.panel(Some(Panel::Inbox)),
            "monitor" => self.panel(Some(Panel::Monitor)),
            "focus" => self.panel(Some(Panel::Focus)),
            "dashboard"
                if self.tools.hub.tabs.contains(&Panel::Dashboard) && !self.tools.hub.sharing =>
            {
                self.panel(Some(Panel::Dashboard))
            }
            "weather" if self.tools.hub.weather.report.is_some() => {
                self.panel(Some(Panel::Weather))
            }
            "open" => {
                if let Some(client) = self.ui.chat_badge {
                    self.clear_light(client);
                    self.chat.dismiss(client, now());
                    self.refresh_chat();
                    bus::open_chat(self.conn, client, self.chat.watch(client).item.as_ref());
                }
            }
            _ => {}
        }
    }

    fn update_header(&mut self) {
        if self.options.standalone {
            return;
        }
        let (kind, key) = if !self.ui.allowed
            || !self.ui.prefs.inline
            || self.ui.clock.active()
            || matches!(self.ui.motion.shape.layout, Layout::Pair(_))
        {
            ("", String::new())
        } else {
            match self.mode {
                Mode::Compact if self.last_track.is_some() => {
                    let t = self.last_track.as_ref().unwrap();
                    let key = if t.art == "demo" || self.cover.image.is_some() {
                        t.art.clone()
                    } else {
                        String::new()
                    };
                    (if t.playing { "music" } else { "paused" }, key)
                }
                Mode::ChatBadge => match self.ui.chat_badge {
                    Some(Client::Wechat) => ("wechat", String::new()),
                    Some(Client::DingTalk) => ("dingtalk", String::new()),
                    None => ("", String::new()),
                },
                Mode::Live(Panel::Focus) => {
                    ("focus", crate::hub::clock(self.tools.hub.focus.seconds))
                }
                Mode::Live(Panel::Dashboard) => ("dashboard", self.tools.dashboard_clock()),
                Mode::Live(Panel::Weather) => (
                    "weather",
                    self.tools.hub.weather.compact().unwrap_or_default(),
                ),
                Mode::Hidden | Mode::Summary
                    if !self.tools.shelf.paths.is_empty()
                        && !self.tools.hub.sharing
                        && !matches!(self.tools.hub.idle.as_str(), "hidden" | "dashboard") =>
                {
                    ("files", self.tools.shelf.paths.len().to_string())
                }
                Mode::Summary => {
                    let s = self.tools.monitor.last();
                    let pct =
                        |v: Option<f64>| v.map_or("—".into(), |r| format!("{:.0}%", r * 100.));
                    (
                        "summary",
                        format!("{}|{}", pct(s.cpu), pct(s.memory.map(|(u, t)| u / t))),
                    )
                }
                _ => ("", String::new()),
            }
        };
        if self
            .header
            .as_ref()
            .is_some_and(|(last, v)| *last == kind && *v == key)
        {
            return;
        }
        if matches!(kind, "music" | "paused") {
            let cover = self
                .cover
                .image
                .as_ref()
                .filter(|_| self.cover.pending.is_none());
            let tone = cover
                .map(|art| {
                    let (r, g, b) = crate::hub::Accent::Art.resolve(Some(art), art.color);
                    format!(
                        "#{:02x}{:02x}{:02x}",
                        (255. * r) as u8,
                        (255. * g) as u8,
                        (255. * b) as u8
                    )
                })
                .unwrap_or_default();
            bus::desktop(self.conn, "art-accent", &tone);
            let thumb = crate::draw::thumbnail(cover, key == "demo");
            bus::compact(self.conn, kind, &thumb);
        } else {
            bus::compact(self.conn, kind, &key);
        }
        self.header = Some((kind, key));
        self.send_progress();
    }

    fn send_progress(&self) {
        if !matches!(
            self.tools.hub.style.theme,
            crate::hub::Theme::Adaptive
                | crate::hub::Theme::Mist
                | crate::hub::Theme::Vinyl
                | crate::hub::Theme::Liquid
        ) || !self
            .header
            .as_ref()
            .is_some_and(|(kind, _)| matches!(*kind, "music" | "paused"))
        {
            return;
        }
        let time = now();
        let Some(t) = self.ui.track(time).filter(|t| t.length > 0.) else {
            bus::desktop(self.conn, "progress", "");
            return;
        };
        bus::desktop(
            self.conn,
            "progress",
            &format!("{:.4}", t.elapsed(time) / t.length),
        );
    }

    pub fn panel(&mut self, panel: Option<Panel>) {
        self.tools.arrange = Default::default();
        self.ui.pinned = None;
        self.spectrum.stop();
        self.tools.hub.style.spectrum = None;
        self.navigate(panel);
        self.ui.ai_alert = None;
        self.ui.panel = panel;
        if matches!(panel, Some(Panel::Usage | Panel::Detail(_)))
            || panel == Some(Panel::Dashboard) && self.tools.hub.dashboard_enabled(Panel::Usage)
        {
            self.refresh_usage(false);
        }
        self.ui.clock = ClockHover::default();
        self.ui.reset();
        self.press = None;
        self.wake();
    }
    pub fn refresh_usage(&mut self, notify: bool) {
        let u = &mut self.tools.usage;
        let cursor = self.tools.hub.cursor;
        let selected = (self.ui.panel == Some(Panel::Usage))
            .then(|| u.overview_items().nth(cursor))
            .flatten();
        let triggered = u.refresh();
        self.ui.ai_summary = u.summary && u.visible().any(|i| u.valid(i).is_some());
        if let Some(Panel::Detail(i)) = self.ui.panel {
            if !u.services[i].enabled {
                self.ui.panel = Some(Panel::Usage);
            }
        }
        if self.ui.panel == Some(Panel::Usage) {
            self.tools.hub.cursor = u
                .overview_items()
                .position(|item| Some(item) == selected)
                .unwrap_or_else(|| cursor.min(u.overview_items().count() - 1));
        }
        if self
            .ui
            .ai_alert
            .is_some_and(|(i, _)| !u.alerts || !u.alerting(i))
        {
            self.ui.ai_alert = None;
        }
        if let Some(i) = triggered.filter(|_| {
            notify
                && self.ui.allowed
                && self.ui.panel.is_none()
                && !self.ui.dragging()
                && self.press.is_none()
                && chat::global_banners()
        }) {
            self.ui.ai_alert = Some((i, now() + 5.));
        }
        if notify && u.alerts && self.ui.allowed {
            if let Some(i) = u
                .reset_events
                .iter()
                .position(|v| *v)
                .filter(|_| chat::global_banners())
            {
                self.tools.hub.hint(
                    crate::usage::NAMES[i],
                    crate::i18n::tr("计量周期已结束"),
                    Panel::Usage,
                    now(),
                );
            }
        }
        if self.tools.hub.keyboard && matches!(self.ui.panel, Some(Panel::Usage | Panel::Detail(_)))
        {
            self.describe();
        }
    }
    fn projection(&self) -> Projection {
        let shape = self.ui.motion.shape;
        let mut projection = self.surface.project(shape);
        // The old allocation can remain in use until the compositor acknowledges a resize.
        if self.surface.width > self.ui.prefs.available.width
            || self.surface.height > self.ui.prefs.available.height
        {
            projection.scale = projection
                .scale
                .min(self.ui.prefs.available.project(shape).scale);
        }
        projection
    }
    pub fn coords(&self, x: f64, y: f64) -> (f64, f64) {
        self.projection().coords(x, y)
    }
    fn pointer_coords(&self) -> Option<(f64, f64)> {
        self.pointer.map(|(x, y)| self.coords(x, y))
    }
    fn seek_at(&self, x: f64) -> f64 {
        self.ui.motion.shape.fraction(self.coords(x, 0.).0)
    }
    pub fn configure(&mut self, prefs: Preferences, online: bool, glow: f64) {
        if self.ui.prefs.inline != prefs.inline {
            self.header = None;
            self.ui.clock = ClockHover::default();
        }
        let surface = prefs.surface();
        if surface != self.ui.prefs.surface() {
            self.tools.cancel_card();
            self.tools.launcher.drag = None;
            self.press = None;
            self.ui.stop_drag();
            unsafe { gtk_window_set_default_size(self.window, surface.width, surface.height) };
        }
        self.ui.prefs = prefs;
        self.options.glow = glow;
        if self.options.online != online {
            self.options.online = online;
            self.cover = Covers::new(online);
        }
        if !prefs.tray {
            self.chat.block();
            self.refresh_chat();
        }
        self.wake();
    }
    pub fn chat_event(
        &mut self,
        client: Client,
        owner: String,
        path: Option<String>,
        event: Event,
        at: f64,
    ) {
        if !self.ui.prefs.tray {
            return;
        }
        match event {
            Event::Count(n) if n > 0 => {
                let count = n.min(u32::MAX as i64) as u32;
                let last = self.chat.watch(client).unread_count();
                if count > last && chat::banners_allowed(client) {
                    self.mark_unread(client, count);
                } else if count < last {
                    self.tools.hub.reminders.decrease(client, count);
                    self.wake();
                }
            }
            Event::Clear | Event::Count(_) => self.clear_light(client),
            _ => {}
        }
        if let Some(path) = path {
            if event == Event::Overlay {
                bus::check_overlay(self.conn, owner, path, false);
                return;
            }
            self.chat.watch_mut(client).item = Some((owner, path));
        }
        if self.chat.event(client, event, at) {
            if !self.ui.allowed || !chat::banners_allowed(client) {
                self.chat.dismiss(client, at);
            }
            self.refresh_chat();
        }
    }

    fn chat_client(&self) -> Option<Client> {
        self.ui
            .notice
            .as_ref()
            .and_then(Notice::client)
            .or(self.ui.chat_badge)
            .or_else(|| {
                self.ui
                    .badge()
                    .filter(|_| self.mode == Mode::ChatBadge && self.ui.notice.is_none())
            })
    }

    fn stop_chat_timer(&mut self) {
        if self.chat_timer != 0 {
            unsafe {
                g_source_remove(self.chat_timer);
            }
            self.chat_timer = 0;
        }
    }

    pub fn refresh_chat(&mut self) {
        self.stop_chat_timer();
        if !self.ui.allowed
            || self
                .ui
                .notice
                .as_ref()
                .is_some_and(|n| n.client().is_none())
        {
            return;
        }
        if self.press.is_some()
            || (self.over_notification()
                && self.chat.presenting()
                && self.ui.notice.as_ref().and_then(Notice::client).is_some())
        {
            self.chat_timer = unsafe { g_timeout_add(250, refresh_chat, NIL) };
            return;
        }
        let at = now();
        let (hint, delay) = loop {
            let (hint, delay) = self.chat.advance(at);
            if let Some(Hint::Full(client) | Hint::Badge(client)) = hint {
                if !chat::banners_allowed(client) {
                    self.chat.dismiss(client, at);
                    continue;
                }
            }
            break (hint, delay);
        };
        if let Some(ms) = delay {
            self.chat_timer = unsafe { g_timeout_add(ms, refresh_chat, NIL) };
        }
        let previous = self
            .ui
            .notice
            .as_ref()
            .and_then(Notice::client)
            .map(Hint::Full)
            .or(self.ui.chat_badge.map(Hint::Badge));
        if previous == hint {
            return;
        }
        self.ui.chat_badge = None;
        self.ui.notice = None;
        self.icon = None;
        if let Some(hint) = hint {
            let client = match hint {
                Hint::Full(client) => {
                    self.mark_unread(client, self.chat.watch(client).unread_count());
                    self.ui.reset();
                    self.stop_timer();
                    self.ui.indicator = None;
                    self.indicator_ack = None;
                    self.ui.notice = Some(Notice::chat(client));
                    self.tools.hub.record_tray(client, crate::usage::now());
                    client
                }
                Hint::Badge(client) => {
                    self.ui.chat_badge = Some(client);
                    client
                }
            };
            self.icon = Art::icon(unsafe { gtk_widget_get_display(self.area) }, client.icon());
        }
        self.wake();
    }

    fn stop_timer(&mut self) {
        if self.indicator_timer != 0 {
            unsafe {
                g_source_remove(self.indicator_timer);
            }
            self.indicator_timer = 0;
        }
    }
    pub fn cancel_indicator(&mut self, serial: u32) {
        if self.ui.clear_indicator(serial) {
            self.stop_timer();
            self.indicator_ack = None;
            self.wake();
        }
    }
    pub fn indicate(&mut self, event: Indicator) {
        let serial = event.serial;
        let duration = event.duration();
        if self.press.is_some() || !self.ui.show_indicator(event) {
            bus::send(self.conn, c"IndicatorDeclined", serial);
            return;
        }
        self.indicator_ack = Some(serial);
        self.stop_timer();
        self.indicator_timer = unsafe { g_timeout_add(duration, expire_indicator, NIL) };
        self.wake();
    }
    pub fn sync(&mut self, serial: u32, allowed: bool, notice: Option<Notice>) {
        if self.tools.hub.reminders.showing_until.is_some() {
            if allowed && notice.is_none() && self.ui.allowed {
                return;
            }
            self.tools.hub.reminders.showing_until = None;
        }
        if !allowed {
            self.stop_redraw_timers();
            self.spectrum.stop();
            self.tools.hub.style.spectrum = None;
            self.ui.pinned = None;
            self.finish_keyboard();
            self.tools.hub.style.previous_cover = None;
            self.tools.hub.style.panel_motion = Default::default();
            self.ui.ai_alert = None;
            self.tools.hub.toast = None;
        }
        if allowed && self.ui.allowed && notice.is_none() && self.chat_client().is_some() {
            return;
        }
        self.native_chat = None;
        self.stop_chat_timer();
        if !allowed {
            self.chat.block();
        } else if let Some(n) = &notice {
            self.chat.interrupt(Client::from_icon(&n.icon), now());
        }
        self.ui.chat_badge = None;
        if !allowed || notice.is_some() {
            self.stop_timer();
            self.indicator_ack = None;
            self.ui.indicator = None;
        }
        self.connected = true;
        self.ui.allowed = allowed;
        self.update_light();
        self.tools.launcher.drag = None;
        self.tools.cancel_card();
        self.press = None;
        self.ui.reset();
        self.icon = notice
            .as_ref()
            .and_then(|n| Art::icon(unsafe { gtk_widget_get_display(self.area) }, &n.icon));
        self.ack = notice.as_ref().map(|_| serial);
        self.ui.notice = notice;
        if !allowed {
            self.ui.clock = ClockHover::default();
            self.ui.motion.advance(Mode::Hidden, now(), false);
            self.input();
            self.pointer = None;
        } else if self.ui.notice.is_none() && self.pointer.is_some() {
            self.ui.pointer(true, now());
        }
        self.refresh_chat();
        self.wake();
    }

    pub fn wake(&mut self) {
        unsafe {
            if !self.ticking {
                self.ui.motion.wake(now());
                self.ticking = gtk_widget_add_tick_callback(self.area, tick, NIL, NIL) != 0;
            }
            gtk_widget_queue_draw(self.area);
        }
    }

    fn frame(&mut self) -> bool {
        let at = now();
        self.prepare_desktop(at);
        let old_layout = self.ui.motion.shape.layout;
        let (mode, keep) = self.ui.update_view(at, self.animate, Some(&self.tools.hub));
        self.refresh_edge_panel(mode);
        if let Mode::Panel(p) = mode {
            self.tools.normalize_panel(p);
        }
        if old_layout != self.ui.motion.shape.layout
            || mode != self.mode
            || !self.tools.card_still_valid()
        {
            self.tools.cancel_card();
            self.tools.launcher.drag = None;
            self.press = None;
            self.ui.stop_drag();
        }
        if mode != Mode::Panel(Panel::Dashboard) || !self.ui.allowed || self.tools.hub.sharing {
            self.tools.arrange = Default::default();
        }
        let turning = self.tools.update_card_page(at);
        let panel_moving = self.tools.update_panel_motion(
            mode,
            at,
            self.ui.allowed && self.animate && self.ui.prefs.animate,
        );
        if let Some(track) = self.ui.track(at) {
            self.cover.request(&track.art);
            if self.last_track.as_ref().is_none_or(|last| {
                last.sampled != track.sampled || last.owner != track.owner || last.id != track.id
            }) {
                self.last_track = Some(track.clone());
            }
            if self
                .press
                .as_ref()
                .is_some_and(|p| !matches!(p.hit, Hit::Open(_) | Hit::Tool(_)) && !p.matches(track))
            {
                self.press = None;
                self.ui.stop_drag();
            }
        } else {
            // A panel, notification or idle summary can outlive playback.
            // Do not retain the last full-size cover until the island hides.
            self.last_track = None;
            self.cover.request("");
            if self.ui.dragging() {
                self.press = None;
                self.ui.stop_drag();
            }
        }
        self.mode = mode;
        let hover = self
            .pointer_coords()
            .and_then(|(x, y)| self.hit(x, y))
            .filter(|h| !matches!(h, Hit::Seek(_) | Hit::Volume(_)));
        let pointer = self.pointer_coords();
        let wants_audio = self.ui.allowed
            && !self.audio_blocked
            && !self.tools.hub.sharing
            && mode == Mode::Expanded
            && self.ui.motion.shape.layout.has_spectrum()
            && self.ui.track(at).is_some_and(|t| t.playing);
        let levels = self
            .spectrum
            .update(wants_audio && self.ui.demo.is_none(), at);
        let style = &mut self.tools.hub.style;
        style.spectrum = if wants_audio && self.ui.demo.is_some() {
            Some(crate::spectrum::demo(at))
        } else {
            levels
        };
        style.light_point = pointer;
        style.hover_panel = self.ui.panel.is_none() && matches!(mode, Mode::Panel(_));
        style.pinned = self.ui.pinned.is_some();
        if style.hovered != hover {
            style.hovered = hover;
            style.hover_at = at;
        }
        let motion = self.animate && self.ui.prefs.animate && !style.lite;
        if !motion
            || self.last_track.is_none()
            || self.ui.motion.shape.h <= 0.
            || (at - style.cover_at) * style.speed >= 0.28
        {
            style.previous_cover = None;
        }
        let dashboard = matches!(
            mode,
            Mode::Panel(Panel::Dashboard) | Mode::Live(Panel::Dashboard)
        );
        let sample_usage = self.ui.allowed
            && (self.tools.usage.summary
                || self.tools.usage.alerts
                || (dashboard || mode == Mode::Hidden && self.tools.hub.idle == "dashboard")
                    && self.tools.hub.dashboard_enabled(Panel::Usage)
                || matches!(mode, Mode::Panel(Panel::Usage | Panel::Detail(_))));
        if sample_usage && self.usage_timer == 0 {
            self.usage_timer = unsafe { g_timeout_add(5000, sample_usage_records, NIL) };
        } else if !sample_usage && self.usage_timer != 0 {
            unsafe {
                g_source_remove(self.usage_timer);
            }
            self.usage_timer = 0;
        }
        let monitoring = matches!(mode, Mode::Panel(Panel::Monitor) | Mode::Summary)
            || dashboard
                && self
                    .tools
                    .dashboard_monitor_visible(mode, self.ui.inline_mode(mode));
        if monitoring && self.monitor_timer == 0 {
            self.tools.monitor.sample(at);
            self.monitor_timer = unsafe { g_timeout_add(1000, sample_monitor, NIL) };
        } else if !monitoring && self.monitor_timer != 0 {
            unsafe {
                g_source_remove(self.monitor_timer);
            }
            self.monitor_timer = 0;
            self.tools.monitor.pause();
        }
        self.update_header();
        self.input();
        unsafe {
            gtk_widget_queue_draw(self.area);
        }
        self.schedule_redraw(keep || turning || panel_moving, at)
    }

    fn input(&mut self) {
        let surface = unsafe { gtk_native_get_surface(self.window) };
        if surface.is_null() {
            return;
        }
        let shape = self.ui.motion.shape;
        let projection = self.projection();
        let glass = matches!(
            self.tools.hub.style.theme,
            crate::hub::Theme::Glass | crate::hub::Theme::Liquid
        );
        if let Some(bounds) = self.region.update(shape, projection, glass) {
            bus::desktop(self.conn, "glass", &bounds);
        }
        self.region.apply(surface);
    }
    fn hit(&self, x: f64, y: f64) -> Option<Hit> {
        self.ui.surface_hit(&self.tools, self.mode, now(), x, y)
    }
    fn paint(&mut self, cr: Ptr) {
        let shape = self.ui.motion.shape;
        let hot = self.pointer_coords().and_then(|(x, y)| self.hit(x, y));
        let projection = self.projection();
        View {
            pulse: self.ui.clock.pulse.map(|mut pulse| {
                pulse.x *= self.ui.prefs.scale / projection.scale;
                pulse
            }),
            mode: self.mode,
            tools: &self.tools,
            opacity: self.ui.prefs.opacity,
            shape,
            track: self.last_track.as_ref(),
            cover: self.cover.image.as_ref(),
            notice: self.ui.notice.as_ref(),
            chat_badge: self.ui.badge().filter(|_| self.mode == Mode::ChatBadge),
            indicator: self.ui.indicator.as_ref(),
            icon: self.icon.as_ref(),
            time: now(),
            animate: self.animate && self.ui.prefs.animate,
            drag: self.ui.drag,
            volume_drag: self.ui.volume_drag,
            glow: if self.tools.hub.style.theme == crate::hub::Theme::Black {
                0.
            } else {
                self.options.glow
            },
            hot,
        }
        .draw_projected(cr, projection);
        // Only advance the tutorial when the requested interaction actually
        // reaches a visible frame. Banners and ignored hovers never count.
        if let Some(origin) = self.guide_origin {
            if !self.ui.allowed || self.tools.hub.sharing {
                self.guide_origin = None;
            } else if !matches!(self.mode, Mode::Panel(_) | Mode::Expanded) {
                self.guide_origin = Some(self.mode);
            } else if self.mode != origin && shape.h >= 100. && shape.opacity > 0.8 {
                let kind = match self.mode {
                    Mode::Expanded => "player",
                    Mode::Panel(_) if self.ui.panel.is_none() => "temporary",
                    _ => "panel",
                };
                bus::desktop(self.conn, "guide-painted", kind);
                self.guide_origin = None;
            }
        }
        if self.mode == Mode::Notice && shape.h >= 20. && shape.note >= 0.25 {
            if let Some(serial) = self.ack.take() {
                bus::send(self.conn, c"Painted", serial);
                if self.over_notification() {
                    bus::desktop(self.conn, "hover", "on");
                }
            }
        }
        if self.mode == Mode::Indicator && shape.h >= 24. {
            if let Some(serial) = self.indicator_ack.take() {
                bus::send(self.conn, c"IndicatorPainted", serial);
            }
        }
    }
    fn press_target(&self, hit: Hit) -> Option<&Track> {
        if self.mode == Mode::Panel(Panel::Music) {
            if let Hit::Tool(Action::Row(index) | Action::Star(index)) = hit {
                let row = self.tools.hub.row(Panel::Music, index)?;
                return self.ui.players.get(&row.id);
            }
        }
        self.ui.track(now())
    }
    fn act(&mut self, p: Press, action: Hit) {
        if action == Hit::Tool(Action::ToggleFocus) {
            self.toggle_running_focus();
            return;
        }
        if let Hit::Tool(Action::Later(serial, minutes)) = action {
            if self.mode == Mode::Notice {
                self.defer_notice(serial, minutes);
            }
            return;
        }
        if let Hit::Companion(side) = action {
            if !self.ui.allowed || !matches!(self.ui.motion.shape.layout, Layout::Pair(_)) {
                return;
            }
            if self.mode == Mode::Notice {
                if side == Side::Focus && self.tools.hub.focus.started {
                    self.tools.hub.focus.action(0, crate::usage::now());
                    self.focus_changed();
                    self.wake();
                } else if side == Side::Music && self.ui.track(now()).is_some_and(|t| t.can_pause) {
                    self.act(p, Hit::Toggle);
                }
                return;
            }
            if side == Side::Focus {
                self.panel(Some(Panel::Focus));
            } else if self.ui.track(now()).is_some() {
                self.panel(None);
                self.ui.expanded = true;
                self.ui.pointer(true, now() - self.ui.prefs.hover);
            }
            return;
        }
        if let Hit::Tool(action) = action {
            if action == Action::Select(Panel::Focus)
                && self.mode == Mode::Compact
                && self.tools.hub.compact_timer()
            {
                self.panel(Some(Panel::Focus));
                return;
            }
            if (matches!(action, Action::Repeat | Action::Shuffle | Action::Source(_))
                || self.mode == Mode::Panel(Panel::Music)
                    && matches!(action, Action::Row(_) | Action::Star(_) | Action::Button(_)))
                && self.press_target(p.hit).is_none_or(|t| !p.matches(t))
            {
                return;
            }
            if !matches!(
                self.mode,
                Mode::Panel(_)
                    | Mode::Summary
                    | Mode::AiSummary
                    | Mode::AiAlert(_)
                    | Mode::Live(_)
                    | Mode::Toast(_)
                    | Mode::Expanded
            ) {
                return;
            }
            if self.ui.clock.from_edge
                && !matches!(action, Action::Hold | Action::Close | Action::Select(_))
            {
                if let Mode::Panel(panel) = self.mode {
                    self.panel(Some(panel));
                }
            }
            match action {
                Action::ShowPlayer if self.ui.track(now()).is_some_and(|t| p.matches(t)) => {
                    self.panel(None);
                    self.ui.toggle_pin(now());
                    self.wake();
                }
                Action::More if self.mode == Mode::Expanded => {
                    let tab = if self.tools.hub.tabs.contains(&Panel::Music) {
                        Panel::Music
                    } else {
                        self.tools.hub.default_panel()
                    };
                    self.panel(Some(tab));
                    self.tools.hub.toggle_more(tab);
                }
                Action::Settings if self.mode == Mode::Expanded => {
                    bus::send(self.conn, c"Preferences", 0)
                }
                Action::Hold if self.mode == Mode::Expanded => {
                    if self.ui.track(now()).is_some_and(|t| p.matches(t)) {
                        self.ui.toggle_pin(now());
                        self.wake();
                    }
                }
                Action::Hold => {
                    if let Mode::Panel(panel) = self.mode {
                        self.panel(Some(panel));
                    }
                }
                Action::Shuffle | Action::Repeat if self.mode == Mode::Expanded => {
                    self.adjust_option(usize::from(action == Action::Repeat))
                }
                Action::Source(delta) => self.switch_source(delta),
                Action::Select(panel) => self.panel(Some(panel)),
                Action::Close => self.panel(None),
                _ => {
                    self.tool_action(action);
                    self.wake();
                }
            }
            return;
        }
        if let Hit::Open(serial) = action {
            if serial == crate::reminders::REPLAY
                && self.ui.notice.as_ref().is_some_and(|n| n.serial == serial)
            {
                self.open_replay();
                return;
            }
            let tray = self.chat_client().filter(|c| serial == c.serial());
            if let Some(c) = tray
                .or_else(|| {
                    self.native_chat
                        .filter(|(s, _)| *s == serial)
                        .map(|(_, c)| c)
                })
                .or_else(|| {
                    self.ui
                        .notice
                        .as_ref()
                        .and_then(|n| Client::from_icon(&n.icon))
                })
            {
                self.clear_light(c);
            }
            if let Some(client) = tray {
                self.chat.dismiss(client, now());
                self.refresh_chat();
                bus::open_chat(self.conn, client, self.chat.watch(client).item.as_ref());
            } else if serial == 0 && self.ui.notice.as_ref().is_some_and(|n| n.serial == 0) {
                self.ui.notice = None;
                self.wake();
            } else if self.ui.notice.as_ref().is_some_and(|n| n.serial == serial) {
                bus::send(self.conn, c"Open", serial);
            }
            return;
        }
        let at = now();
        let Some(t) = self.ui.track(at) else {
            return;
        };
        if !p.matches(t)
            || !(self.mode == Mode::Expanded
                || self.mode == Mode::Panel(Panel::Music)
                || self.mode == Mode::Compact && action == Hit::Toggle
                || matches!(
                    self.ui.motion.shape.layout,
                    Layout::Pair(
                        Pair::Tools(_, Side::Music) | Pair::Notice(Side::Music) | Pair::Triple
                    )
                ))
        {
            return;
        }
        let Some(captured) = p.track else {
            return;
        };
        if self.ui.demo.is_some() {
            let mut t = t.clone();
            t.position = t.elapsed(at);
            match action {
                Hit::Toggle => {
                    t.playing = !t.playing;
                    t.paused = !t.playing;
                }
                Hit::Seek(f) => t.position = f * t.length,
                Hit::Volume(f) => t.volume = Some(f),
                Hit::Next | Hit::Previous => {
                    t.title = if t.title == "落日航线" {
                        "星河夜航"
                    } else {
                        "落日航线"
                    }
                    .into();
                    t.position = 0.;
                }
                Hit::Open(_) | Hit::Tool(_) | Hit::Companion(_) => (),
            }
            t.sampled = at;
            self.ui.demo = Some(t);
        } else if let Hit::Volume(f) = action {
            bus::set_volume(self, &captured.owner, f);
        } else {
            bus::control(self, captured.owner, &captured.id, captured.length, action);
        }
        self.wake();
    }
}

unsafe extern "C" fn sample_usage_records(_: Ptr) -> i32 {
    let mut keep = false;
    with(|a| {
        keep = a.usage_timer != 0;
        if keep {
            let was_visible = a.ui.ai_summary || a.ui.ai_alert.is_some();
            a.refresh_usage(true);
            if was_visible
                || a.ui.ai_summary
                || a.ui.ai_alert.is_some()
                || a.tools.hub.toast.is_some()
                || matches!(
                    a.mode,
                    Mode::Panel(Panel::Usage | Panel::Detail(_) | Panel::Dashboard)
                )
                || a.tools.hub.idle == "dashboard"
            {
                a.wake();
            }
        }
    });
    keep as i32
}
unsafe extern "C" fn sample_monitor(_: Ptr) -> i32 {
    let mut keep = false;
    with(|a| {
        keep = a.monitor_timer != 0;
        if keep {
            a.tools.monitor.sample(now());
            a.update_header();
            unsafe {
                gtk_widget_queue_draw(a.area);
            }
        }
    });
    keep as i32
}
unsafe extern "C" fn refresh_chat(_: Ptr) -> i32 {
    with(|a| {
        a.chat_timer = 0;
        a.refresh_chat();
    });
    0
}
unsafe extern "C" fn expire_indicator(_: Ptr) -> i32 {
    with(|a| {
        a.indicator_timer = 0;
        a.indicator_ack = None;
        a.ui.indicator = None;
        a.wake();
    });
    0
}
unsafe extern "C" fn tick(_: Ptr, _: Ptr, _: Ptr) -> i32 {
    let mut keep = false;
    with(|a| keep = a.frame());
    keep as i32
}
unsafe extern "C" fn paint(_: Ptr, cr: Ptr, _: i32, _: i32, _: Ptr) {
    with(|a| a.paint(cr));
}
unsafe extern "C" fn resize(_: Ptr, width: i32, height: i32, _: Ptr) {
    if width > 0 && height > 0 {
        with(|a| {
            a.surface = Surface { width, height };
            a.region.invalidate();
            a.input();
        });
    }
}
unsafe extern "C" fn animation_changed(_: Ptr, _: Ptr, _: Ptr) {
    with(|a| {
        a.animate = animations();
        a.wake();
    });
}
fn animations() -> bool {
    let mut enabled = 1i32;
    unsafe {
        g_object_get(
            gtk_settings_get_default(),
            c"gtk-enable-animations".as_ptr(),
            &mut enabled,
            std::ptr::null::<i8>(),
        );
    }
    enabled != 0
}
unsafe extern "C" fn check_bridge(application: Ptr) -> i32 {
    with(|a| {
        if !a.connected {
            eprintln!(
                "Island: no GNOME bridge. Enable island@local or try island --standalone-demo."
            );
            unsafe { g_application_quit(application) };
        }
    });
    0
}
unsafe extern "C" fn stop(app: Ptr) -> i32 {
    unsafe { g_application_quit(app) };
    0
}
unsafe extern "C" fn realized(_: Ptr, _: Ptr) {
    with(|a| {
        a.region.invalidate();
        a.input();
    });
}

pub(crate) fn connect(obj: Ptr, name: &CStr, handler: *const (), data: Ptr) {
    unsafe {
        g_signal_connect_data(obj, name.as_ptr(), handler, data, NIL, 0);
    }
}
