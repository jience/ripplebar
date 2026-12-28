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
    hit: Hit,
    owner: String,
    track_id: String,
}
struct Covers {
    url: String,
    image: Option<Art>,
    tasks: Sender<String>,
    results: Receiver<(String, Option<Vec<u8>>)>,
    waiting: bool,
}
impl Covers {
    fn new(online: bool) -> Self {
        let (tasks, jobs) = mpsc::channel::<String>();
        let (done, results) = mpsc::channel();
        std::thread::spawn(move || {
            while let Ok(mut uri) = jobs.recv() {
                // Drop superseded covers before doing disk or network I/O.
                for newer in jobs.try_iter() {
                    uri = newer;
                }
                let data = art::bytes(&uri, online);
                if done.send((uri, data)).is_err() {
                    break;
                }
            }
        });
        Self {
            url: String::new(),
            image: None,
            tasks,
            results,
            waiting: false,
        }
    }
    fn request(&mut self, url: &str) {
        if self.url == url {
            return;
        }
        self.url = url.to_owned();
        self.image = None;
        if url == "demo" {
            self.image = Art::demo();
            return;
        }
        if url.is_empty() {
            return;
        }
        if self.tasks.send(url.to_owned()).is_ok() && !self.waiting {
            self.waiting = true;
            unsafe {
                g_timeout_add(45, cover_ready, NIL);
            }
        }
    }
}

unsafe extern "C" fn cover_ready(_: Ptr) -> i32 {
    let mut keep = false;
    with(|a| {
        while let Ok((url, bytes)) = a.cover.results.try_recv() {
            if url == a.cover.url {
                a.cover.image = bytes.as_deref().and_then(Art::album);
                a.tools.hub.style.cover_at = now();
                a.cover.waiting = false;
                a.wake();
            }
        }
        keep = a.cover.waiting && !a.cover.url.is_empty() && a.cover.url != "demo";
        a.cover.waiting = keep;
    });
    keep as i32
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
    cover: Covers,
    icon: Option<Art>,
    pub mode: Mode,
    animate: bool,
    ticking: bool,
    pointer: Option<(f64, f64)>,
    surface: Surface,
    press: Option<Press>,
    last_track: Option<Track>,
    mask: (i32, i32),
    mask_layout: Layout,
    mask_scale: f64,
    ack: Option<u32>,
    indicator_ack: Option<u32>,
    indicator_timer: u32,
    connected: bool,
    header: Option<(&'static str, String)>,
}

impl App {
    fn over_notification(&self) -> bool {
        self.mode == Mode::Notice
            && self
                .pointer_coords()
                .is_some_and(|(x, y)| matches!(self.hit(x, y), Some(Hit::Open(_))))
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
            "toggle" if self.ui.drag.is_none() => {
                if let Some(t) = self.ui.track(now()).filter(|t| t.can_pause) {
                    let p = Press {
                        start: CX,
                        hit: Hit::Toggle,
                        owner: t.owner.clone(),
                        track_id: t.id.clone(),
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
            "monitor" => self.panel(Some(Panel::Monitor)),
            "focus" => self.panel(Some(Panel::Focus)),
            "open" => {
                if let Some(client) = self.ui.chat_badge {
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
                Mode::Hidden | Mode::Summary
                    if !self.tools.shelf.paths.is_empty() && self.tools.hub.idle != "hidden" =>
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
            let thumb = crate::draw::thumbnail(self.cover.image.as_ref(), key == "demo");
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
            crate::hub::Theme::Adaptive | crate::hub::Theme::Vinyl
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
        self.navigate(panel);
        self.ui.ai_alert = None;
        if matches!(panel, Some(Panel::Usage | Panel::Detail(_))) {
            self.refresh_usage(false);
        }
        self.ui.clock = ClockHover::default();
        self.ui.panel = panel;
        self.ui.reset();
        self.press = None;
        self.wake();
    }
    pub fn refresh_usage(&mut self, notify: bool) {
        let u = &mut self.tools.usage;
        let triggered = u.refresh();
        self.ui.ai_summary = u.summary && u.visible().any(|i| u.valid(i).is_some());
        if let Some(Panel::Detail(i)) = self.ui.panel {
            if !u.services[i].enabled {
                self.ui.panel = Some(Panel::Usage);
            }
        }
        if self
            .ui
            .ai_alert
            .is_some_and(|(i, _)| !u.alerts || u.valid(i).is_none_or(|r| r.percent() < u.limit(i)))
        {
            self.ui.ai_alert = None;
        }
        if let Some(i) = triggered.filter(|_| {
            notify
                && self.ui.allowed
                && self.ui.panel.is_none()
                && self.ui.drag.is_none()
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
        self.header = None;
        self.ui.clock = ClockHover::default();
        let surface = prefs.surface();
        if surface != self.ui.prefs.surface() {
            self.press = None;
            self.ui.drag = None;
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
        self.mask = (-1, -1);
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
                    self.ui.reset();
                    self.stop_timer();
                    self.ui.indicator = None;
                    self.indicator_ack = None;
                    self.ui.notice = Some(Notice::chat(client));
                    self.tools.hub.record(
                        client.name(),
                        crate::i18n::tr("有未读提醒，点击打开"),
                        crate::usage::now(),
                    );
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
        if !allowed {
            self.finish_keyboard();
            self.ui.ai_alert = None;
            self.tools.hub.toast = None;
        }
        if allowed && self.ui.allowed && notice.is_none() && self.chat_client().is_some() {
            return;
        }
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
        if old_layout != self.ui.motion.shape.layout || mode != self.mode {
            self.press = None;
            self.ui.drag = None;
        }
        if let Some(track) = self.ui.track(at) {
            self.cover.request(&track.art);
            if self.last_track.as_ref().is_none_or(|last| {
                last.sampled != track.sampled || last.owner != track.owner || last.id != track.id
            }) {
                self.last_track = Some(track.clone());
            }
            if self.press.as_ref().is_some_and(|p| {
                !matches!(p.hit, Hit::Open(_) | Hit::Tool(_))
                    && (p.owner != track.owner || p.track_id != track.id)
            }) {
                self.press = None;
                self.ui.drag = None;
            }
        } else if mode == Mode::Hidden && !keep {
            self.last_track = None;
            self.cover.request("");
        }
        self.mode = mode;
        let sample_usage = self.ui.allowed
            && (self.tools.usage.summary
                || self.tools.usage.alerts
                || matches!(self.ui.panel, Some(Panel::Usage | Panel::Detail(_))));
        if sample_usage && self.usage_timer == 0 {
            self.usage_timer = unsafe { g_timeout_add(5000, sample_usage_records, NIL) };
        } else if !sample_usage && self.usage_timer != 0 {
            unsafe {
                g_source_remove(self.usage_timer);
            }
            self.usage_timer = 0;
        }
        let monitoring = matches!(mode, Mode::Panel(Panel::Monitor) | Mode::Summary);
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
        let keep = keep || self.extra_motion(at);
        self.ticking = keep;
        keep
    }

    fn input(&mut self) {
        let shape = self.ui.motion.shape;
        let projection = self.projection();
        let scale = projection.scale;
        let size = if shape.opacity < 0.05 {
            (0, 0)
        } else {
            (
                (shape.w * scale).round() as i32,
                (shape.h * scale).round() as i32,
            )
        };
        if self.mask == size && self.mask_layout == shape.layout && self.mask_scale == scale {
            return;
        }
        if self.tools.hub.style.theme == crate::hub::Theme::Glass || self.mask == (-1, -1) {
            let text = if self.tools.hub.style.theme == crate::hub::Theme::Glass {
                format!(
                    "{},{},{}",
                    size.0,
                    size.1,
                    (shape.radius * scale).ceil() as i32
                )
            } else {
                String::new()
            };
            bus::desktop(self.conn, "glass", &text);
        }
        let surface = unsafe { gtk_native_get_surface(self.window) };
        if surface.is_null() {
            return;
        }
        let rects: Vec<_> = (0..size.1)
            .flat_map(|y| {
                shape
                    .spans((y as f64 + 0.5) / scale)
                    .into_iter()
                    .flatten()
                    .filter_map(move |(l, r)| {
                        let left = projection.x(l).round() as i32;
                        let right = projection.x(r).round() as i32;
                        (right > left).then_some(Rect {
                            x: left,
                            y,
                            width: right - left,
                            height: 1,
                        })
                    })
            })
            .collect();
        unsafe {
            let region = cairo_region_create_rectangles(rects.as_ptr(), rects.len() as i32);
            gdk_surface_set_input_region(surface, region);
            cairo_region_destroy(region);
        }
        self.mask = size;
        self.mask_layout = shape.layout;
        self.mask_scale = scale;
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
            chat_badge: self.ui.chat_badge.filter(|_| self.mode == Mode::ChatBadge),
            indicator: self.ui.indicator.as_ref(),
            icon: self.icon.as_ref(),
            time: now(),
            animate: self.animate && self.ui.prefs.animate,
            drag: self.ui.drag,
            glow: if self.tools.hub.style.theme == crate::hub::Theme::Black {
                0.
            } else {
                self.options.glow
            },
            hot,
        }
        .draw_projected(cr, projection);
        if self.mode == Mode::Notice && shape.h >= 20. {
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
    fn act(&mut self, p: Press, action: Hit) {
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
            match action {
                Action::Select(panel) => self.panel(Some(panel)),
                Action::Close => self.panel(None),
                Action::Settings => bus::send(self.conn, c"Preferences", 0),
                _ => {
                    self.tool_action(action);
                    self.wake();
                }
            }
            return;
        }
        if let Hit::Open(serial) = action {
            if let Some(client) = self.chat_client().filter(|c| serial == c.serial()) {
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
        if t.owner != p.owner
            || t.id != p.track_id
            || !(self.mode == Mode::Expanded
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
        let mut t = t.clone();
        if self.ui.demo.is_some() {
            t.position = t.elapsed(at);
            match action {
                Hit::Toggle => {
                    t.playing = !t.playing;
                    t.paused = !t.playing;
                }
                Hit::Seek(f) => t.position = f * t.length,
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
        } else {
            bus::control(self, p.owner, &p.track_id, t.length, action);
        }
        self.wake();
    }
}

unsafe extern "C" fn sample_usage_records(_: Ptr) -> i32 {
    let mut keep = false;
    with(|a| {
        keep = a.usage_timer != 0;
        if keep {
            a.refresh_usage(true);
            a.wake();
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
            a.mask = (-1, -1);
            a.input();
        });
    }
}
unsafe extern "C" fn motion(_: Ptr, x: f64, y: f64, _: Ptr) {
    with(|a| {
        let held = a.over_notification();
        a.pointer = Some((x, y));
        let (x, y) = a.coords(x, y);
        if a.over_notification() != held {
            bus::desktop(a.conn, "hover", if held { "off" } else { "on" });
        }
        let over_timer = a.mode == Mode::Compact
            && a.ui
                .motion
                .shape
                .card_at(x, y)
                .is_some_and(|c| c.part == Part::Focus);
        a.ui.pointer(!over_timer, now());
        let cursor = if a.hit(x, y).is_some() {
            c"pointer"
        } else {
            c"default"
        };
        unsafe { gtk_widget_set_cursor_from_name(a.area, cursor.as_ptr()) };
        a.wake();
    });
}
unsafe extern "C" fn leave(_: Ptr, _: Ptr) {
    with(|a| {
        a.pointer = None;
        if a.ui.notice.is_some() {
            bus::desktop(a.conn, "hover", "off");
        }
        a.ui.pointer(false, now());
        a.wake();
    });
}
unsafe extern "C" fn begin(_: Ptr, x: f64, y: f64, _: Ptr) {
    with(|a| {
        let start = x;
        let (x, y) = a.coords(x, y);
        let Some(hit) = a.hit(x, y) else {
            return;
        };
        let track = a.ui.track(now());
        a.press = Some(Press {
            start,
            hit,
            owner: track.map(|t| t.owner.clone()).unwrap_or_default(),
            track_id: track.map(|t| t.id.clone()).unwrap_or_default(),
        });
        a.tools.hub.style.clicked = Some((x, y, now()));
        if let Hit::Seek(f) = hit {
            a.ui.drag = Some(f);
        }
        a.wake();
    });
}
unsafe extern "C" fn drag(_: Ptr, dx: f64, _: f64, _: Ptr) {
    with(|a| {
        if let Some(p) = &a.press {
            if matches!(p.hit, Hit::Seek(_)) {
                a.ui.drag = Some(a.seek_at(p.start + dx));
                a.wake();
            }
        }
    });
}
unsafe extern "C" fn end(_: Ptr, dx: f64, dy: f64, _: Ptr) {
    with(|a| {
        let Some(p) = a.press.take() else {
            return;
        };
        a.ui.drag = None;
        let action = if matches!(p.hit, Hit::Seek(_)) {
            Hit::Seek(a.seek_at(p.start + dx))
        } else if dx.hypot(dy) < 12. {
            p.hit
        } else {
            a.wake();
            return;
        };
        a.act(p, action);
    });
}
unsafe extern "C" fn cancel(_: Ptr, _: Ptr, _: Ptr) {
    with(|a| {
        a.press = None;
        a.ui.drag = None;
        a.wake();
    });
}
unsafe extern "C" fn middle_click(_: Ptr, clicks: i32, x: f64, y: f64, _: Ptr) {
    with(|a| {
        let (x, y) = a.coords(x, y);
        if clicks != 1 || a.press.is_some() || !a.ui.motion.shape.contains(x, y) {
            return;
        }
        if a.ui
            .motion
            .shape
            .card_at(x, y)
            .is_some_and(|c| c.part == Part::Focus)
        {
            return;
        }
        if let Some(track) = a.ui.middle_click(a.mode, now()) {
            let p = Press {
                start: x,
                hit: Hit::Toggle,
                owner: track.owner.clone(),
                track_id: track.id.clone(),
            };
            a.act(p, Hit::Toggle);
        }
    });
}
unsafe extern "C" fn demo_notice(_: Ptr, _: i32, _: f64, _: f64, _: Ptr) {
    with(|a| {
        if let Some(client) = a
            .chat_client()
            .filter(|_| matches!(a.mode, Mode::ChatBadge | Mode::Notice))
        {
            a.chat.dismiss(client, now());
            a.refresh_chat();
            return;
        }
        if a.ui.notice.is_none()
            && a.ui.indicator.is_none()
            && (a.ui.demo.is_none() || a.ui.panel.is_some())
        {
            a.panel(if a.ui.panel.is_some() {
                None
            } else {
                Some(a.tools.hub.default_panel())
            });
            return;
        }
        if a.ui.demo.is_none()
            || a.ui.indicator.is_some()
            || a.ui.notice.as_ref().is_some_and(|n| n.serial != 0)
        {
            return;
        }
        a.ui.notice = if a.ui.notice.is_some() {
            None
        } else {
            Some(Notice::demo())
        };
        a.wake();
    });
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
        a.mask = (-1, -1);
        a.input();
    });
}

pub(crate) fn connect(obj: Ptr, name: &CStr, handler: *const (), data: Ptr) {
    unsafe {
        g_signal_connect_data(obj, name.as_ptr(), handler, data, NIL, 0);
    }
}

// GApplication forwards the request to the instance launched by GNOME.
// Only this instance owns the Wayland surface anchored beneath the clock.
unsafe extern "C" fn command_line(application: Ptr, command: Ptr, data: Ptr) -> i32 {
    let mut argc = 0;
    let args = unsafe { g_application_command_line_get_arguments(command, &mut argc) };
    let request = if argc == 2 {
        unsafe { text(*args.add(1)) }
    } else {
        String::new()
    };
    unsafe { g_strfreev(args) };
    let running = STATE.with_borrow(|s| s.is_some());
    if Panel::parse(&request).is_some() || request == "close" {
        if !running {
            return 2;
        }
        with(|a| a.panel(Panel::parse(&request)));
        return 0;
    }
    if request == "wechat-status" {
        if !running {
            return 2;
        }
        with(|a| {
            for client in chat::CLIENTS {
                let w = a.chat.watch(client);
                let status = string(&format!(
                    "RippleBar {}  {}信号（本次运行）  图标变化={}  请求注意={}  角标更新={}  备用提示={}  系统允许横幅={}  灵动岛可见条件={}\n",
                    env!("CARGO_PKG_VERSION"),
                    client.name(),
                    w.icons,
                    w.alerts,
                    w.badges,
                    w.shown,
                    chat::banners_allowed(client),
                    a.ui.allowed
                ));
                unsafe {
                    g_application_command_line_print(command, c"%s".as_ptr(), status.as_ptr());
                }
            }
        });
        return 0;
    }
    if request == "preview" || request == "end-preview" {
        if !running {
            return 2;
        }
        with(|a| {
            a.press = None;
            a.ui.preview(request == "preview", now());
            if a.pointer.is_some() {
                a.ui.pointer(true, now());
            }
            a.wake();
        });
        return 0;
    }
    if !running {
        unsafe { activate(application, data) };
    }
    0
}

unsafe fn activate(application: Ptr, data: Ptr) {
    // options lives until g_application_run() returns.
    let options = unsafe { *(data as *const Options) };
    unsafe {
        let window = gtk_application_window_new(application);
        let area = gtk_drawing_area_new();
        gtk_window_set_title(window, c"RippleBar".as_ptr());
        gtk_window_set_decorated(window, 0);
        gtk_window_set_resizable(window, 0);
        let surface = Preferences::default().surface();
        gtk_window_set_default_size(window, surface.width, surface.height);
        gtk_widget_set_focusable(window, 0);
        gtk_widget_set_focusable(area, 0);
        gtk_widget_add_css_class(window, c"island".as_ptr());
        let css = gtk_css_provider_new();
        gtk_css_provider_load_from_string(css,c"window.island, window.island > decoration { background: transparent; border: none; box-shadow: none; padding: 0; margin: 0; border-radius: 0; }".as_ptr());
        gtk_style_context_add_provider_for_display(gtk_widget_get_display(window), css, 800);
        g_object_unref(css);
        gtk_window_set_child(window, area);
        gtk_drawing_area_set_draw_func(area, paint, NIL, NIL);
        connect(area, c"resize", resize as *const (), NIL);

        let mouse = gtk_event_controller_motion_new();
        connect(mouse, c"enter", motion as *const (), NIL);
        connect(mouse, c"motion", motion as *const (), NIL);
        connect(mouse, c"leave", leave as *const (), NIL);
        gtk_widget_add_controller(area, mouse);
        desktop::install(area);
        crate::transfer::install(area);
        let gesture = gtk_gesture_drag_new();
        connect(gesture, c"drag-begin", begin as *const (), NIL);
        connect(gesture, c"drag-update", drag as *const (), NIL);
        connect(gesture, c"drag-end", end as *const (), NIL);
        connect(gesture, c"cancel", cancel as *const (), NIL);
        gtk_widget_add_controller(area, gesture);
        connect(window, c"realize", realized as *const (), NIL);
        connect(window, c"map", realized as *const (), NIL);
        connect(
            gtk_settings_get_default(),
            c"notify::gtk-enable-animations",
            animation_changed as *const (),
            NIL,
        );
        let conn = g_application_get_dbus_connection(application);
        let mut ui = Ui::default();
        let middle = gtk_gesture_click_new();
        gtk_gesture_single_set_button(middle, 2);
        connect(middle, c"pressed", middle_click as *const (), NIL);
        gtk_widget_add_controller(area, middle);
        let click = gtk_gesture_click_new();
        gtk_gesture_single_set_button(click, 3);
        connect(click, c"pressed", demo_notice as *const (), NIL);
        gtk_widget_add_controller(area, click);
        if options.standalone {
            ui.allowed = true;
            ui.preview(true, now());
        } else if conn.is_null() {
            eprintln!("Island: no session bus");
            g_application_quit(application);
            return;
        } else {
            bus::start(conn);
            g_timeout_add(5000, check_bridge, application);
        }
        STATE.replace(Some(App {
            ui,
            chat: chat::Inbox::default(),
            chat_timer: 0,
            window,
            area,
            tools: Tools::default(),
            monitor_timer: 0,
            usage_timer: 0,
            conn,
            options,
            media: Media::default(),
            mode: Mode::Hidden,
            surface,
            mask: (-1, -1),
            mask_layout: Layout::Standard,
            mask_scale: 0.,
            cover: Covers::new(options.online),
            icon: None,
            press: None,
            last_track: None,
            ack: None,
            indicator_timer: 0,
            indicator_ack: None,
            pointer: None,
            ticking: false,
            connected: false,
            header: None,
            animate: animations(),
        }));
        gtk_widget_set_visible(window, 1);
        with(|a| {
            // GTK may have installed its initial decoration mask during map.
            a.mask = (-1, -1);
            a.start_desktop();
            a.wake();
        });
        g_unix_signal_add(2, stop, application);
        g_unix_signal_add(15, stop, application);
    }
}

const HANDLES_COMMAND_LINE: i32 = 1 << 3;

unsafe fn run_application(application: Ptr, options: &Options) -> i32 {
    connect(
        application,
        c"command-line",
        command_line as *const (),
        std::ptr::from_ref(options).cast_mut().cast(),
    );
    let verb = if let Some(tool) = options.tool {
        tool
    } else if options.wechat_status {
        c"wechat-status"
    } else if options.demo {
        c"preview"
    } else if options.end_demo {
        c"end-preview"
    } else {
        c"run"
    };
    let mut argv = [c"island".as_ptr(), verb.as_ptr(), std::ptr::null()];
    let status = unsafe { g_application_run(application, 2, argv.as_mut_ptr().cast()) };
    STATE.replace(None);
    unsafe { g_object_unref(application) };
    status
}

#[test]
fn preview_request_does_not_open_an_unmanaged_window() {
    unsafe extern "C" {
        fn g_application_new(id: Str, flags: i32) -> Ptr;
    }
    // A local GApplication exercises actual argument marshalling without a display.
    let options = Options {
        tool: None,
        demo: true,
        end_demo: false,
        standalone: false,
        wechat_status: false,
        online: false,
        glow: 0.6,
    };
    let app = unsafe { g_application_new(std::ptr::null(), HANDLES_COMMAND_LINE) };
    assert_eq!(unsafe { run_application(app, &options) }, 2);
}

pub fn launch(options: Options) -> Result<(), String> {
    unsafe {
        let id = if options.standalone {
            c"io.github.island.Notch.Demo"
        } else {
            c"io.github.island.Notch"
        };
        let application = gtk_application_new(id.as_ptr(), HANDLES_COMMAND_LINE);
        let status = run_application(application, &options);
        if status == 0 {
            Ok(())
        } else if options.demo
            || options.end_demo
            || options.wechat_status
            || options.tool.is_some()
        {
            Err(
                "无法连接新版灵动岛。请启用或更新 island@local。独立预览请使用 --standalone-demo。"
                    .into(),
            )
        } else {
            Err(format!("GTK exited with {status}"))
        }
    }
}
