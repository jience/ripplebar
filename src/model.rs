//! Time is in monotonic seconds. No GTK or D-Bus side effects in this module.
use std::collections::BTreeMap;
mod layout;
pub use layout::*;

pub const WIDTH: i32 = 512;
pub const CX: f64 = WIDTH as f64 / 2.;
pub const SEEK_X: f64 = CX - 80.;
pub const SEEK_W: f64 = 243.;
pub const SEEK_Y: f64 = 83.;
pub const BUTTON_Y: f64 = 134.;

#[derive(Clone, Debug, Default)]
pub struct Track {
    pub volume: Option<f64>,
    pub shuffle: Option<bool>,
    pub repeat: String,
    pub owner: String,
    pub id: String,
    pub title: String,
    pub artist: String,
    pub art: String,
    pub playing: bool,
    pub paused: bool,
    pub can_pause: bool,
    pub can_next: bool,
    pub can_prev: bool,
    pub can_seek: bool,
    pub length: f64,
    pub position: f64,
    pub rate: f64,
    pub sampled: f64,
}

impl Track {
    pub fn demo() -> Self {
        Self {
            owner: "demo".into(),
            id: "/demo/1".into(),
            title: "落日航线".into(),
            artist: "南岸".into(),
            art: "demo".into(),
            volume: Some(0.64),
            shuffle: Some(false),
            repeat: "None".into(),
            playing: true,
            can_pause: true,
            can_next: true,
            can_prev: true,
            can_seek: true,
            length: 246.,
            position: 92.,
            rate: 1.,
            ..Self::default()
        }
    }

    pub fn elapsed(&self, now: f64) -> f64 {
        let mut value = self.position;
        if self.playing {
            value += (now - self.sampled).max(0.) * self.rate;
        }
        if self.length > 0. {
            value.clamp(0., self.length)
        } else {
            value.max(0.)
        }
    }
    pub fn seekable(&self) -> bool {
        self.can_seek
            && self.length > 0.
            && !self.id.is_empty()
            && self.id != "/org/mpris/MediaPlayer2/TrackList/NoTrack"
    }
    pub fn supports(&self, option: usize) -> bool {
        match option {
            0 => self.shuffle.is_some(),
            1 => !self.repeat.is_empty(),
            2 | 3 => self.volume.is_some(),
            _ => false,
        }
    }
}

#[derive(Default)]
pub struct Players {
    entries: BTreeMap<String, (Track, u64, f64)>,
    pub chosen: Option<String>,
    order: u64,
}

impl Players {
    pub fn sources<'a>(&'a self, peers: &'a BTreeMap<String, String>) -> Vec<(&'a str, &'a Track)> {
        let mut seen = std::collections::BTreeSet::new();
        peers
            .iter()
            .filter_map(|(name, owner)| {
                let t = self.get(owner)?;
                if !(t.playing || t.paused) || !seen.insert(owner) {
                    return None;
                }
                let key = name.strip_prefix("org.mpris.MediaPlayer2.").unwrap_or(name);
                let label = key
                    .split('.')
                    .next()
                    .filter(|v| !v.is_empty())
                    .unwrap_or(key);
                Some((label, t))
            })
            .take(40)
            .collect()
    }
    // Selecting a second player changes the routing only. Starting playback
    // remains an explicit transport action, even for paused players.
    pub fn switch(
        &mut self,
        peers: &BTreeMap<String, String>,
        current: Option<&str>,
        delta: isize,
    ) -> bool {
        if delta == 0 {
            return self.chosen.take().is_some();
        }
        let available = self.sources(peers);
        if available.len() < 2 {
            return false;
        }
        let next = available
            .iter()
            .position(|(_, t)| Some(t.owner.as_str()) == current)
            .map_or(if delta < 0 { available.len() - 1 } else { 0 }, |i| {
                (i as isize + delta).rem_euclid(available.len() as isize) as usize
            });
        self.chosen = Some(available[next].1.owner.clone());
        true
    }

    pub fn update(&mut self, track: Track, now: f64) {
        let previous = self.entries.get(&track.owner);
        let order = if track.playing && !previous.is_some_and(|p| p.0.playing) {
            self.order + 1
        } else {
            previous.map_or(0, |p| p.1)
        };
        self.update_ordered(track, now, order);
    }

    // The bus observes playback starts before the corresponding metadata
    // replies. Different players can return those replies in any order.
    pub(crate) fn update_ordered(&mut self, track: Track, now: f64, order: u64) {
        if !track.playing && !track.paused && self.chosen.as_deref() == Some(&track.owner) {
            self.chosen = None;
        }
        let prev = self.entries.get(&track.owner);
        let was_playing = prev.is_some_and(|p| p.0.playing);
        self.order = self.order.max(order);
        // Paused players discovered during startup must not reveal stale media.
        let deadline = if !track.paused {
            0.
        } else if was_playing {
            now + 5.
        } else {
            prev.map_or(0., |p| p.2)
        };
        self.entries
            .insert(track.owner.clone(), (track, order, deadline));
    }
    pub fn remove(&mut self, owner: &str) {
        if self.chosen.as_deref() == Some(owner) {
            self.chosen = None;
        }
        self.entries.remove(owner);
    }
    pub fn get(&self, owner: &str) -> Option<&Track> {
        Some(&self.entries.get(owner)?.0)
    }
    pub fn current(&self, now: f64) -> Option<&Track> {
        if let Some(t) = self
            .chosen
            .as_deref()
            .and_then(|s| self.get(s))
            .filter(|t| t.playing || t.paused)
        {
            return Some(t);
        }
        self.entries
            .values()
            .filter(|(t, _, until)| t.playing || t.paused && *until > now)
            .max_by_key(|(t, order, _)| (t.playing, *order))
            .map(|e| &e.0)
    }
}

#[derive(Default, Clone)]
pub struct Notice {
    pub serial: u32,
    pub title: String,
    pub body: String,
    pub icon: String,
}
impl Notice {
    pub fn chat(client: crate::chat::Client) -> Self {
        Self {
            serial: client.serial(),
            title: client.name().into(),
            body: crate::i18n::tr("有未读提醒，点击打开").into(),
            icon: client.icon().into(),
        }
    }
    pub fn client(&self) -> Option<crate::chat::Client> {
        crate::chat::CLIENTS
            .into_iter()
            .find(|c| c.serial() == self.serial && self.icon == c.icon())
    }
    pub fn demo() -> Self {
        Self {
            serial: 0,
            title: "林夏".into(),
            body: "今晚一起去看日落吗？".into(),
            icon: "demo".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IndicatorKind {
    Volume,
    Muted,
    Brightness,
    Headphones,
    Output,
    Charging,
    Battery,
    Charged,
}

#[derive(Debug)]
pub struct Indicator {
    pub serial: u32,
    pub kind: IndicatorKind,
    pub percent: i32,
    pub label: String,
}

impl Indicator {
    pub fn new(serial: u32, kind: &str, percent: i32, label: String) -> Option<Self> {
        use IndicatorKind::*;
        let kind = match kind {
            "volume" => Volume,
            "muted" => Muted,
            "brightness" => Brightness,
            "headphones" => Headphones,
            "output" => Output,
            "charging" => Charging,
            "battery" => Battery,
            "charged" => Charged,
            _ => return None,
        };
        let percent = match kind {
            Headphones | Output => -1,
            Muted => 0,
            Volume => percent.clamp(0, 200),
            _ => percent.clamp(0, 100),
        };
        Some(Self {
            serial,
            kind,
            percent,
            label,
        })
    }
    pub fn duration(&self) -> u32 {
        use IndicatorKind::*;
        match self.kind {
            Volume | Muted | Brightness => 1500,
            _ => 2400,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Mode {
    #[default]
    Hidden,
    Compact,
    Expanded,
    Notice,
    ChatBadge,
    Indicator,
    Panel(crate::tools::Panel),
    Summary,
    AiSummary,
    AiAlert(usize),
    Live(crate::tools::Panel),
    Toast(crate::tools::Panel),
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Effect {
    #[default]
    Ripple,
    Aurora,
    Sparks,
    Jelly,
    None,
}
impl Effect {
    pub fn parse(name: &str) -> Self {
        match name {
            "aurora" => Self::Aurora,
            "sparks" => Self::Sparks,
            "jelly" => Self::Jelly,
            "none" => Self::None,
            _ => Self::Ripple,
        }
    }
    pub fn duration(self) -> f64 {
        match self {
            Self::Ripple => 0.96,
            Self::Aurora => 1.1,
            Self::Sparks => 0.94,
            Self::Jelly => 0.8,
            Self::None => 0.,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    pub effect: Effect,
    pub start: f64,
    pub x: f64,
}

#[derive(Default)]
pub struct ClockHover {
    inside: bool,
    open: bool,
    pub from_edge: bool,
    left_at: f64,
    pub pulse: Option<Pulse>,
}

impl ClockHover {
    pub fn active(&self) -> bool {
        self.open
    }
    fn release(&mut self, now: f64) {
        self.inside = false;
        self.left_at = now;
    }
    pub fn cancel_edge(&mut self) {
        if self.from_edge {
            *self = Self::default();
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub layout: Layout,
    pub scale: f64,
    pub radius: f64,
    pub w: f64,
    pub h: f64,
    pub detail: f64,
    pub note: f64,
    pub split: f64,
    pub seam: (f64, f64),
    pub opacity: f64,
}

impl Shape {
    pub fn for_mode(mode: Mode) -> Self {
        let (w, h) = match mode {
            Mode::Hidden => (160., 0.),
            Mode::Compact => (220., 40.),
            Mode::Expanded => (380., 166.),
            Mode::Notice => (328., 103.),
            Mode::ChatBadge => (170., 40.),
            Mode::Indicator => (296., 60.),
            Mode::Panel(crate::tools::Panel::Monitor) => (392., 177.),
            Mode::Panel(_) => (392., 226.),
            Mode::Live(_) => (280., 42.),
            Mode::Toast(_) => (342., 68.),
            Mode::Summary => (302., 40.),
            Mode::AiSummary => (320., 42.),
            Mode::AiAlert(_) => (344., 72.),
        };
        Self {
            layout: Layout::Standard,
            scale: 1.,
            radius: 28.,
            w,
            h,
            detail: (mode == Mode::Expanded) as u8 as f64,
            note: (mode == Mode::Notice) as u8 as f64,
            split: 0.,
            seam: (0., 0.),
            opacity: (mode != Mode::Hidden) as u8 as f64,
        }
    }

    fn bottom_radius(&self) -> f64 {
        (self.h * 0.45).min(self.radius)
    }

    // The largest equal-inset rectangle touches each bottom arc at 45°.
    pub fn glass_inset(&self) -> f64 {
        self.bottom_radius() * (1. - std::f64::consts::FRAC_1_SQRT_2)
    }

    // Each scanline is used both for the Cairo path and for the GDK input mask.
    pub fn half_width(&self, y: f64) -> f64 {
        let shoulder = 14_f64.min(self.h * 0.4);
        let radius = self.bottom_radius();
        let cut = |r: f64, d: f64| r - (r * r - d * d).max(0.).sqrt();
        if y < shoulder {
            self.w / 2. + cut(shoulder, shoulder - y)
        } else if y > self.h - radius {
            self.w / 2. - cut(radius, y - self.h + radius)
        } else {
            self.w / 2.
        }
    }

    pub fn contains(&self, x: f64, y: f64) -> bool {
        y >= 0.
            && y < self.h
            && self.opacity > 0.05
            && self
                .spans(y)
                .into_iter()
                .flatten()
                .any(|(l, r)| x >= l && x < r)
    }
}

pub struct Motion {
    pub shape: Shape,
    pub speed: f64,
    velocity: [f64; 7],
    last: f64,
}
impl Default for Motion {
    fn default() -> Self {
        Self {
            shape: Shape::for_mode(Mode::Hidden),
            speed: 1.,
            velocity: [0.; 7],
            last: 0.,
        }
    }
}
impl Motion {
    pub fn advance(&mut self, mode: Mode, now: f64, animate: bool) -> bool {
        self.step(Shape::for_mode(mode), now, animate, Effect::None)
    }
    fn step(&mut self, goal: Shape, now: f64, animate: bool, effect: Effect) -> bool {
        let dt = (now - self.last).clamp(0., 1. / 24.) * self.speed;
        self.last = now;
        if !animate {
            self.shape = goal;
            self.velocity = [0.; 7];
            return false;
        }
        let s = &mut self.shape;
        if let Layout::Pair(pair) = goal.layout {
            s.seam = pair.seam();
        }
        s.layout = goal.layout;
        let (omega, damping) = match effect {
            Effect::Jelly => (17.0, 1.12),
            Effect::Aurora => (12.5, 1.67),
            Effect::Ripple => (14., 1.53),
            Effect::Sparks => (16., 1.52),
            Effect::None if goal.note > 0. && s.note < 0.98 => (21., 1.41),
            Effect::None => (if goal.h > s.h { 22. } else { 27. }, 1.65),
        };
        let mut moving = false;
        for (i, (value, target)) in [
            (&mut s.w, goal.w),
            (&mut s.h, goal.h),
            (&mut s.detail, goal.detail),
            (&mut s.note, goal.note),
            (&mut s.opacity, goal.opacity),
            (&mut s.scale, goal.scale),
            (&mut s.split, goal.split),
        ]
        .into_iter()
        .enumerate()
        {
            let v = &mut self.velocity[i];
            let steps = (dt * 240.).ceil().max(1.) as usize;
            let step = dt / steps as f64;
            for _ in 0..steps {
                let force = if effect == Effect::Jelly && i == 0 {
                    omega * 0.79
                } else {
                    omega
                };
                *v += (force * force * (target - *value) - damping * force * *v) * step;
                *value += *v * step;
            }
            let eps = if i < 2 { 0.2 } else { 0.002 };
            if (*value - target).abs() < eps && v.abs() < eps * 15. {
                *value = target;
                *v = 0.;
            } else {
                moving = true;
            }
        }
        s.h = s.h.max(0.);
        // Keep spring overshoot inside the logical canvas, including both shoulders.
        let max_width = match s.layout {
            Layout::Standard => 398. + (CANVAS_WIDTH - 426.) * s.split.clamp(0., 1.),
            Layout::Pair(_) => CANVAS_WIDTH,
            _ => CANVAS_WIDTH - 28.,
        };
        s.w = s.w.min(max_width);
        s.h = s.h.min(CANVAS_HEIGHT - 1.);
        s.scale = s.scale.clamp(MIN_SCALE, MAX_SCALE);
        s.split = s.split.clamp(0., 1.);
        moving
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Hit {
    Companion(Side),
    Tool(crate::tools::Action),
    Previous,
    Toggle,
    Next,
    Seek(f64),
    Volume(f64),
    Open(u32),
}
pub fn hit(mode: Mode, track: Option<&Track>, serial: u32, x: f64, y: f64) -> Option<Hit> {
    if !Shape::for_mode(mode).contains(x, y) {
        return None;
    }
    if matches!(mode, Mode::Notice | Mode::ChatBadge) {
        return Some(Hit::Open(serial));
    }
    let track = track?;
    if mode != Mode::Expanded {
        return None;
    }
    if (y - SEEK_Y).abs() <= 12.
        && (SEEK_X - 5. ..=SEEK_X + SEEK_W + 5.).contains(&x)
        && track.seekable()
    {
        return Some(Hit::Seek(fraction(x)));
    }
    if (y - BUTTON_Y).abs() <= 20. {
        if (x - CX).abs() <= 22. && track.can_pause {
            return Some(Hit::Toggle);
        }
        if (x - CX + 64.).abs() <= 22. && track.can_prev {
            return Some(Hit::Previous);
        }
        if (x - CX - 64.).abs() <= 22. && track.can_next {
            return Some(Hit::Next);
        }
    }
    None
}
pub fn fraction(x: f64) -> f64 {
    ((x - SEEK_X) / SEEK_W).clamp(0., 1.)
}

#[derive(Clone, Copy)]
pub struct Preferences {
    pub inline: bool,
    pub effect: Effect,
    pub opacity: f64,
    pub radius: f64,
    pub scale: f64,
    pub compact_scale: f64,
    pub notice_scale: f64,
    pub available: Surface,
    pub hover: f64,
    pub leave: f64,
    pub animate: bool,
    pub idle_monitor: bool,
    pub tray: bool,
    pub middle: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            // The standalone preview and displays with no GNOME clock use B.
            inline: false,
            effect: Effect::Ripple,
            opacity: 1.,
            radius: 28.,
            scale: 1.25,
            compact_scale: 1.,
            notice_scale: 1.15,
            available: Surface::MAX,
            hover: 0.15,
            leave: 0.4,
            animate: true,
            idle_monitor: false,
            tray: true,
            middle: true,
        }
    }
}
#[derive(Default)]
pub struct Ui {
    pub pinned: Option<String>,
    pub live: Option<crate::tools::Panel>,
    pub toast: Option<crate::tools::Panel>,
    pub ai_summary: bool,
    pub ai_alert: Option<(usize, f64)>,
    pub clock: ClockHover,
    pub panel: Option<crate::tools::Panel>,
    pub prefs: Preferences,
    pub players: Players,
    pub demo: Option<Track>,
    pub notice: Option<Notice>,
    pub chat_badge: Option<crate::chat::Client>,
    pub unread: Option<crate::chat::Client>,
    pub indicator: Option<Indicator>,
    pub allowed: bool,
    pub expanded: bool,
    pub hovering: bool,
    pub hover_at: f64,
    pub drag: Option<f64>,
    pub volume_drag: Option<f64>,
    pub motion: Motion,
}
impl Ui {
    pub fn dragging(&self) -> bool {
        self.drag.is_some() || self.volume_drag.is_some()
    }
    pub fn stop_drag(&mut self) {
        self.drag = None;
        self.volume_drag = None;
    }
    pub fn badge(&self) -> Option<crate::chat::Client> {
        self.chat_badge
            .or(self.unread.filter(|_| !self.prefs.inline))
    }
    /// Shell has already applied the clock dwell delay. Keep the island
    /// reachable while the pointer crosses between Shell and GTK surfaces.
    pub fn clock_hover(&mut self, inside: bool, x: f64, now: f64, animate: bool) {
        if !inside {
            if !self.clock.from_edge {
                self.clock.release(now);
            }
            return;
        }
        if !self.allowed
            || self.notice.is_some()
            || self.indicator.is_some()
            || self.panel.is_some()
        {
            return;
        }
        if !self.clock.open && animate && self.prefs.animate && self.prefs.effect != Effect::None {
            self.clock.pulse = Some(Pulse {
                effect: self.prefs.effect,
                start: now,
                x: (x / self.prefs.scale).clamp(-100., 100.),
            });
        }
        self.clock.open = true;
        self.clock.inside = true;
        self.clock.from_edge = false;
    }
    // A display without a clock uses the same pulse and GTK hand-off. Don't
    // steal a normal clock hover or interrupt the player's own hover controls.
    pub fn edge_hover(&mut self, inside: bool, x: f64, now: f64, animate: bool) {
        if !inside {
            if self.clock.from_edge {
                self.clock.release(now);
            }
            return;
        }
        if !x.is_finite()
            || (self.clock.open && !self.clock.from_edge)
            || self.pinned.is_some()
            || self.dragging()
            || self.badge().is_some()
            || self.toast.is_some()
            || self.ai_alert.is_some()
            || self.track(now).is_some()
        {
            return;
        }
        self.clock_hover(true, x, now, animate);
        self.clock.from_edge = self.clock.open;
    }
    pub fn inline_mode(&self, mode: Mode) -> bool {
        self.prefs.inline
            && !self.clock.open
            && matches!(
                mode,
                Mode::Compact
                    | Mode::ChatBadge
                    | Mode::Summary
                    | Mode::Live(
                        crate::tools::Panel::Focus
                            | crate::tools::Panel::Weather
                            | crate::tools::Panel::Dashboard
                    )
            )
    }
    pub fn middle_click(&self, mode: Mode, now: f64) -> Option<&Track> {
        if !self.prefs.middle
            || !self.allowed
            || self.notice.is_some()
            || self.indicator.is_some()
            || self.dragging()
            || !matches!(mode, Mode::Compact | Mode::Expanded)
        {
            return None;
        }
        self.track(now).filter(|t| t.can_pause)
    }
    pub fn show_indicator(&mut self, event: Indicator) -> bool {
        if !self.allowed || self.notice.is_some() || self.dragging() {
            return false;
        }
        self.indicator = Some(event);
        true
    }
    pub fn clear_indicator(&mut self, serial: u32) -> bool {
        if self.indicator.as_ref().is_some_and(|e| e.serial == serial) {
            self.indicator = None;
            return true;
        }
        false
    }

    // A preview changes only what is displayed. Keep receiving real MPRIS events.
    pub fn preview(&mut self, enabled: bool, now: f64) {
        self.pinned = None;
        self.reset();
        self.demo = enabled.then(|| Track {
            sampled: now,
            ..Track::demo()
        });
        if self.notice.as_ref().is_some_and(|n| n.serial == 0) {
            self.notice = None;
        }
    }
    pub fn track(&self, now: f64) -> Option<&Track> {
        self.demo
            .as_ref()
            .or_else(|| self.players.current(now))
            .or_else(|| {
                self.players
                    .get(self.pinned.as_deref()?)
                    .filter(|t| t.paused)
            })
    }
    pub fn toggle_pin(&mut self, at: f64) {
        if self.pinned.take().is_none() {
            self.pinned = self.track(at).map(|t| t.owner.clone());
        }
        self.expanded = true;
        self.hover_at = at;
    }
    pub fn pointer(&mut self, inside: bool, now: f64) {
        if inside != self.hovering {
            self.hovering = inside;
            self.hover_at = now;
            if !inside && self.clock.open {
                self.clock.left_at = now;
            }
        }
    }
    pub fn reset(&mut self) {
        self.hovering = false;
        self.expanded = false;
        self.stop_drag();
    }
    pub fn update(&mut self, now: f64, animate: bool) -> (Mode, bool) {
        self.update_view(now, animate, None)
    }
    pub fn update_view(
        &mut self,
        now: f64,
        animate: bool,
        hub: Option<&crate::hub::Hub>,
    ) -> (Mode, bool) {
        if self.ai_alert.is_some_and(|(_, deadline)| now >= deadline) || !self.allowed {
            self.ai_alert = None;
        }
        let animate = animate && self.prefs.animate;
        if !self.allowed
            || self.panel.is_some()
            || self
                .pinned
                .as_ref()
                .is_some_and(|owner| self.track(now).is_none_or(|t| &t.owner != owner))
        {
            self.pinned = None;
        }
        if !self.allowed
            || self.panel.is_some()
            || self.notice.is_some()
            || self.indicator.is_some()
            || (self.clock.from_edge
                && (self.badge().is_some()
                    || self.toast.is_some()
                    || self.ai_alert.is_some()
                    || self.track(now).is_some()
                    || hub.is_some_and(|h| h.sharing)))
            || (self.clock.open
                && !self.clock.inside
                && !self.hovering
                && !self.dragging()
                && now - self.clock.left_at >= self.prefs.leave.max(0.12))
        {
            self.clock = ClockHover::default();
        }
        if !animate
            || self
                .clock
                .pulse
                .is_some_and(|p| now - p.start >= p.effect.duration())
        {
            self.clock.pulse = None;
        }
        let mode = if !self.allowed {
            Mode::Hidden
        } else if self.notice.is_some() {
            Mode::Notice
        } else if self.indicator.is_some() {
            Mode::Indicator
        } else if let Some(panel) = self.panel {
            Mode::Panel(panel)
        } else if let Some((i, _)) = self.ai_alert {
            Mode::AiAlert(i)
        } else if let Some(p) = self.toast {
            Mode::Toast(p)
        } else if self.pinned.is_some() {
            Mode::Expanded
        } else if self.clock.open {
            if self.track(now).is_some() {
                Mode::Expanded
            } else if self.badge().is_some() {
                Mode::ChatBadge
            } else if let Some(p) = self.live {
                Mode::Panel(p)
            } else if self.ai_summary {
                Mode::Panel(crate::tools::Panel::Usage)
            } else if self.clock.from_edge && !self.prefs.idle_monitor {
                Mode::Panel(hub.map_or(crate::tools::Panel::Files, |h| h.default_panel()))
            } else {
                Mode::Panel(crate::tools::Panel::Monitor)
            }
        } else if self.track(now).is_none() {
            if self.badge().is_some() {
                Mode::ChatBadge
            } else if let Some(p) = self.live {
                Mode::Live(p)
            } else if self.ai_summary {
                Mode::AiSummary
            } else if self.prefs.idle_monitor {
                Mode::Summary
            } else {
                Mode::Hidden
            }
        } else {
            if !self.dragging()
                && now - self.hover_at
                    >= if self.hovering {
                        self.prefs.hover
                    } else {
                        self.prefs.leave
                    }
            {
                self.expanded = self.hovering;
            }
            if self.expanded {
                Mode::Expanded
            } else {
                Mode::Compact
            }
        };
        if !self.clock.open && matches!(mode, Mode::Notice | Mode::ChatBadge | Mode::Hidden) {
            self.indicator = None;
            self.reset();
        }
        let layout = hub.map_or(Layout::Standard, |h| {
            h.layout(mode, self.track(now).is_some())
        });
        let inline = self.inline_mode(mode) && !matches!(layout, Layout::Pair(_));
        let mut goal = if inline {
            Shape::for_mode(Mode::Hidden)
        } else if let Some(h) = hub {
            h.presented_shape(mode, layout)
        } else {
            Shape::presented(mode, layout)
        };
        goal.scale = self.prefs.scale_for(mode);
        let effect = self.clock.pulse.map_or(Effect::None, |p| p.effect);
        let moving = self.motion.step(goal, now, animate && self.allowed, effect);
        if hub.is_some_and(|h| h.style.lite) {
            self.motion.shape.split = goal.split;
        }
        self.motion.shape.radius = self.prefs.radius;
        let active = moving
            || self.clock.pulse.is_some()
            || (self.clock.open && !self.clock.inside && !self.hovering)
            || (matches!(mode, Mode::Compact | Mode::Expanded)
                && (self.pinned.is_none() && !self.clock.open && self.hovering != self.expanded
                    || self.track(now).is_some_and(|t| {
                        if t.playing {
                            animate && !inline && !hub.is_some_and(|h| h.style.lite)
                        } else {
                            self.pinned.is_none()
                                && self.demo.is_none()
                                && self.players.chosen.as_deref() != Some(&t.owner)
                        }
                    })));
        (mode, active)
    }
}
