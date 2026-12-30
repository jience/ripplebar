//! Some chat clients blink a tray icon without publishing a desktop notification.
//! No menu entries, chat messages, window titles or tooltip data are read.
use crate::native::*;
use std::collections::BTreeMap;

use std::ffi::CStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Client {
    Wechat,
    DingTalk,
}
pub const CLIENTS: [Client; 2] = [Client::Wechat, Client::DingTalk];
impl Client {
    pub fn name(self) -> &'static str {
        match self {
            Self::Wechat => crate::i18n::tr("微信"),
            Self::DingTalk => crate::i18n::tr("钉钉"),
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Wechat => "wechat",
            Self::DingTalk => "/opt/apps/com.alibabainc.dingtalk/files/logo.ico",
        }
    }
    pub fn desktop(self) -> &'static CStr {
        match self {
            Self::Wechat => c"wechat.desktop",
            Self::DingTalk => c"com.alibabainc.dingtalk.desktop",
        }
    }
    pub fn from_id(name: &str) -> Option<Self> {
        let lower = name.to_ascii_lowercase();
        let id = lower.strip_prefix("application://").unwrap_or(&lower);
        match id.strip_suffix(".desktop").unwrap_or(id) {
            "wechat" | "weixin" | "com.tencent.wechat" => Some(Self::Wechat),
            "com.alibabainc.dingtalk" | "dingtalk" | "dingding" => Some(Self::DingTalk),
            _ => None,
        }
    }
    pub fn from_icon(icon: &str) -> Option<Self> {
        if icon.starts_with("/opt/apps/com.alibabainc.dingtalk/")
            || icon.starts_with("file:///opt/apps/com.alibabainc.dingtalk/")
        {
            return Some(Self::DingTalk);
        }
        let name = icon.rsplit('/').next()?;
        Self::from_id(name.strip_suffix(".png").unwrap_or(name))
    }
    pub fn serial(self) -> u32 {
        u32::MAX - self as u32
    }
}

const FULL_HINT_SECS: f64 = 10.;
const BLINK_GAP: f64 = 2.2;
const QUIET_SECS: f64 = 6.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Icon,
    Overlay,
    Attention,
    Clear,
    Count(i64),
}

#[derive(Default)]
pub struct Watch {
    pub item: Option<(String, String)>,
    due: Option<f64>,
    badge: bool,
    announced: bool,
    pub icons: u64,
    pub alerts: u64,
    pub badges: u64,
    pub shown: u64,
    last_icon: Option<f64>,
    changes: u8,
    attention: bool,
    count: i64,
    last_trigger: Option<f64>,
    last_suppressed: Option<f64>,
}
impl Watch {
    pub fn unread_count(&self) -> u32 {
        self.count.clamp(0, u32::MAX as i64) as u32
    }
    fn recently_handled(&self, at: f64, interval: f64) -> bool {
        [self.last_trigger, self.last_suppressed]
            .into_iter()
            .flatten()
            .any(|t| at - t < interval)
    }
    pub fn event(&mut self, event: Event, at: f64) -> bool {
        let trigger = match event {
            Event::Overlay => return false,
            Event::Icon => {
                self.icons += 1;
                // NewIcon is also sent on login and theme changes. Require
                // three separate changes at blink cadence, once per burst.
                let dt = at - self.last_icon.unwrap_or(f64::NEG_INFINITY);
                if dt < 0.09 {
                    return false;
                }
                self.last_icon = Some(at);
                self.changes = if dt > BLINK_GAP {
                    // A banner or badge can precede the first blink. Keep that
                    // whole burst quiet, even if it lasts past the cooldown.
                    self.announced = self.recently_handled(at, BLINK_GAP);
                    self.badge = false;
                    1
                } else {
                    self.changes.saturating_add(1)
                };
                self.changes >= 3 && !self.announced
            }
            Event::Attention => {
                self.alerts += 1;
                let rising = !self.attention;
                self.attention = true;
                rising
            }
            Event::Clear => {
                // Re-arm tray-only messages. A native banner or explicit
                // dismissal still owns its cooldown across transient clears.
                self.last_trigger = None;
                self.attention = false;
                self.count = 0;
                self.changes = 0;
                self.last_icon = None;
                self.announced = false;
                self.badge = false;
                self.due = None;
                false
            }
            Event::Count(n) => {
                self.badges += 1;
                let increased = n > self.count;
                self.count = n.max(0);
                increased
            }
        };
        if !trigger || self.recently_handled(at, QUIET_SECS) {
            return false;
        }
        self.last_trigger = Some(at);
        self.announced = true;
        true
    }

    // A blink burst can last minutes. Keep one small, non-repeating
    // reminder until the icon settles, using a single one-shot timer.
    pub fn remaining_blink_ms(&self, at: f64) -> Option<u32> {
        let remaining = self.last_icon? + BLINK_GAP - at;
        (self.changes >= 3 && remaining > 0.).then(|| (remaining * 1000.).ceil() as u32)
    }

    fn suppress(&mut self, at: f64) {
        self.last_suppressed = Some(at);
        self.due = None;
        self.badge = false;
        self.announced = true;
    }
}

pub fn sender(pid: u32) -> Option<Client> {
    let path = std::fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    Client::from_id(path.file_name()?.to_str()?)
}

pub fn global_banners() -> bool {
    unsafe {
        let global = g_settings_new(c"org.gnome.desktop.notifications".as_ptr());
        let show = g_settings_get_boolean(global, c"show-banners".as_ptr()) != 0;
        g_object_unref(global);
        show
    }
}
pub fn banners_allowed(client: Client) -> bool {
    unsafe {
        let app = g_settings_new_with_path(
            c"org.gnome.desktop.notifications.application".as_ptr(),
            match client {
                Client::Wechat => c"/org/gnome/desktop/notifications/application/wechat/",
                Client::DingTalk => {
                    c"/org/gnome/desktop/notifications/application/com-alibabainc-dingtalk/"
                }
            }
            .as_ptr(),
        );
        let allowed = global_banners()
            && g_settings_get_boolean(app, c"enable".as_ptr()) != 0
            && g_settings_get_boolean(app, c"show-banners".as_ptr()) != 0;
        g_object_unref(app);
        allowed
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum Hint {
    Full(Client),
    Badge(Client),
}

#[derive(Default)]
pub struct Inbox {
    pub hidden: [bool; 2],
    pub duration: Option<f64>,
    pub owners: BTreeMap<String, Option<Client>>,
    watches: [Watch; 2],
    full: Option<(Client, f64)>,
}
impl Inbox {
    pub fn presenting(&self) -> bool {
        self.full.is_some()
    }
    pub fn watch(&self, client: Client) -> &Watch {
        &self.watches[client as usize]
    }
    pub fn watch_mut(&mut self, client: Client) -> &mut Watch {
        &mut self.watches[client as usize]
    }

    pub fn event(&mut self, client: Client, event: Event, at: f64) -> bool {
        if self.hidden[client as usize] && event != Event::Clear {
            return false;
        }
        let w = self.watch_mut(client);
        if event == Event::Clear {
            w.event(event, at);
            if self.full.is_some_and(|(c, _)| c == client) {
                self.full = None;
            }
            return true;
        }
        if !w.event(event, at) {
            return false;
        }
        if self.full.is_some_and(|(c, _)| c == client) {
            self.full = Some((client, at + self.duration.unwrap_or(FULL_HINT_SECS)));
        } else {
            // Give the native notification a chance to arrive first.
            self.watch_mut(client).due = Some(at + 0.75);
        }
        true
    }

    pub fn forget(&mut self, owner: &str) -> bool {
        let Some(Some(client)) = self.owners.remove(owner) else {
            return false;
        };
        let w = self.watch_mut(client);
        if w.item.as_ref().is_some_and(|(id, _)| id != owner) {
            return false;
        }
        w.item = None;
        w.last_suppressed = None;
        self.event(client, Event::Clear, 0.)
    }
    pub fn dismiss(&mut self, client: Client, now: f64) {
        self.watch_mut(client).suppress(now);
        if self.full.is_some_and(|(c, _)| c == client) {
            self.full = None;
        }
    }
    pub fn block(&mut self) {
        self.full = None;
        for watch in &mut self.watches {
            watch.due = None;
            watch.badge = false;
        }
    }
    pub fn interrupt(&mut self, native: Option<Client>, now: f64) {
        if let Some(client) = native {
            self.dismiss(client, now);
        }
        if let Some((client, until)) = self.full.take() {
            // Preserve a different client's fresh alert if a banner interrupts it.
            if until > now + self.duration.unwrap_or(FULL_HINT_SECS) - 3. {
                self.watch_mut(client).due = Some(now);
            }
        }
    }

    /// Return the next view and the one-shot timeout for the next change.
    pub fn advance(&mut self, now: f64) -> (Option<Hint>, Option<u32>) {
        let delay = |at: f64| ((at - now) * 1000.).ceil().max(1.) as u32;
        let mut due = None;
        for client in CLIENTS {
            let w = self.watch_mut(client);
            if let Some(at) = w.due {
                if now - at > 15. {
                    w.due = None;
                } else if due.is_none_or(|(_, old)| at < old) {
                    due = Some((client, at));
                }
            }
        }
        if let Some((client, until)) = self.full {
            let next = due.map_or(until, |(_, at)| {
                until.min(at.max(until - self.duration.unwrap_or(FULL_HINT_SECS) + 4.))
            });
            if now < next {
                return (Some(Hint::Full(client)), Some(delay(next)));
            }
            self.watch_mut(client).badge = true;
            self.full = None;
        }
        if let Some((client, at)) = due {
            if at <= now {
                let w = self.watch_mut(client);
                w.due = None;
                w.badge = false;
                w.shown += 1;
                self.full = Some((client, now + self.duration.unwrap_or(FULL_HINT_SECS)));
                return self.advance(now);
            }
        }
        let next = due.map(|(_, at)| delay(at));
        for client in CLIENTS {
            let w = self.watch_mut(client);
            if w.badge {
                if let Some(ms) = w.remaining_blink_ms(now) {
                    return (
                        Some(Hint::Badge(client)),
                        Some(next.map_or(ms, |t| t.min(ms))),
                    );
                }
                w.badge = false;
            }
        }
        (None, next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Client::{DingTalk, Wechat};

    #[test]
    fn chat_clients_use_their_own_desktop_ids_and_icons() {
        assert_eq!(Client::from_id("com.alibabainc.dingtalk"), Some(DingTalk));
        assert_eq!(
            Client::from_id("application://com.alibabainc.dingtalk.desktop"),
            Some(DingTalk)
        );
        assert_eq!(
            Client::from_icon("file:///usr/share/icons/hicolor/256x256/apps/wechat.png"),
            Some(Wechat)
        );
        assert_eq!(Client::from_icon(DingTalk.icon()), Some(DingTalk));
        assert_eq!(Client::from_id("other-wechat"), None);
    }

    #[test]
    fn both_trays_can_blink_without_starving_each_other() {
        let mut inbox = Inbox::default();
        for t in [0., 0.5, 1.] {
            for app in CLIENTS {
                inbox.event(app, Event::Icon, t);
            }
        }
        assert_eq!(inbox.advance(1.25), (None, Some(500)));
        assert_eq!(inbox.advance(1.75), (Some(Hint::Full(Wechat)), Some(4000)));
        assert_eq!(inbox.advance(5.75).0, Some(Hint::Full(DingTalk)));
        assert_eq!(inbox.advance(15.75), (None, None));
        for app in CLIENTS {
            assert_eq!(inbox.watch(app).shown, 1);
        }
    }
    #[test]
    fn native_banner_only_suppresses_the_same_client() {
        let mut inbox = Inbox::default();
        inbox.event(Wechat, Event::Count(3), 1.);
        inbox.event(DingTalk, Event::Attention, 1.1);
        inbox.interrupt(Some(Wechat), 1.3);
        assert_eq!(inbox.advance(4.).0, Some(Hint::Full(DingTalk)));
        assert_eq!(inbox.watch(Wechat).shown, 0);
        inbox.dismiss(DingTalk, 5.);
        assert_eq!(inbox.advance(5.), (None, None));
    }
    #[test]
    fn blink_started_with_native_banner_does_not_repeat_after_six_seconds() {
        let mut inbox = Inbox::default();
        inbox.interrupt(Some(Wechat), 0.);
        for i in 0..30 {
            let at = 0.2 + 0.5 * f64::from(i);
            assert!(!inbox.event(Wechat, Event::Icon, at), "repeat at {at}s");
        }
        assert_eq!(inbox.advance(16.), (None, None));
        for t in [18., 18.5, 19.] {
            inbox.event(Wechat, Event::Icon, t);
        }
        assert_eq!(inbox.advance(19.75).0, Some(Hint::Full(Wechat)));
        assert_eq!(inbox.watch(Wechat).shown, 1);
    }

    #[test]
    fn clear_allows_a_new_tray_message_during_the_previous_cooldown() {
        for signal in [Event::Attention, Event::Count(1)] {
            let mut inbox = Inbox::default();
            assert!(inbox.event(Wechat, signal, 0.));
            assert_eq!(inbox.advance(0.75).0, Some(Hint::Full(Wechat)));
            inbox.event(Wechat, Event::Clear, 1.);
            assert_eq!(inbox.advance(1.), (None, None));
            assert!(inbox.event(Wechat, signal, 2.));
            assert_eq!(inbox.advance(2.75).0, Some(Hint::Full(Wechat)));
            assert_eq!(inbox.watch(Wechat).shown, 2);
        }
    }

    #[test]
    fn transient_clear_does_not_unmute_native_banner_echoes() {
        let mut inbox = Inbox::default();
        inbox.interrupt(Some(Wechat), 0.);
        inbox.event(Wechat, Event::Clear, 0.1);
        assert!(!inbox.event(Wechat, Event::Attention, 0.2));
        assert!(!inbox.event(Wechat, Event::Count(1), 0.3));
        assert_eq!(inbox.watch(Wechat).unread_count(), 1);
        assert!(inbox.event(DingTalk, Event::Attention, 0.5));
        assert_eq!(inbox.advance(1.25).0, Some(Hint::Full(DingTalk)));
        assert!(!inbox.event(Wechat, Event::Count(1), 6.5));
        assert!(!inbox.event(Wechat, Event::Attention, 6.6));
        assert_eq!(inbox.watch(Wechat).shown, 0);
    }

    #[test]
    fn a_new_burst_retries_after_the_quiet_period() {
        let mut inbox = Inbox::default();
        inbox.interrupt(Some(Wechat), 0.);
        for t in [4., 4.6, 5.2, 5.8] {
            assert!(!inbox.event(Wechat, Event::Icon, t));
        }
        assert!(inbox.event(Wechat, Event::Icon, 6.4));
        assert_eq!(inbox.advance(7.2).0, Some(Hint::Full(Wechat)));
        inbox.interrupt(None, 8.);
        assert_eq!(inbox.advance(12.).0, Some(Hint::Full(Wechat)));
    }
    #[test]
    fn no_stale_alerts_after_lock_or_read() {
        let mut inbox = Inbox::default();
        inbox.event(Wechat, Event::Attention, 0.);
        inbox.event(DingTalk, Event::Attention, 0.);
        inbox.event(Wechat, Event::Clear, 0.3);
        assert_eq!(inbox.advance(1.).0, Some(Hint::Full(DingTalk)));
        inbox.block();
        assert_eq!(inbox.advance(2.), (None, None));
        inbox.event(Wechat, Event::Count(1), 10.);
        assert_eq!(inbox.advance(30.), (None, None));
    }
    #[test]
    fn one_alert_per_blink_burst() {
        let mut watch = Watch::default();
        assert!(!watch.event(Event::Icon, 0.));
        assert!(!watch.event(Event::Icon, 0.01));
        assert!(!watch.event(Event::Icon, 0.5));
        assert!(watch.event(Event::Icon, 1.));
        for i in 3..60 {
            assert!(!watch.event(Event::Icon, 0.5 * i as f64));
        }
        assert!(!watch.event(Event::Icon, 40.));
        assert!(!watch.event(Event::Icon, 41.));
        assert!(watch.event(Event::Icon, 42.));
    }
    #[test]
    fn sustained_blink_keeps_a_single_reminder_until_quiet() {
        let mut w = Watch::default();
        assert_eq!(w.remaining_blink_ms(0.), None);
        let mut alerts = 0;
        for i in 0..38 {
            if w.event(Event::Icon, i as f64 * 0.8) {
                alerts += 1;
            }
            if i > 13 {
                assert!(w.remaining_blink_ms(i as f64 * 0.8).is_some());
            }
        }
        assert_eq!(alerts, 1);
        assert!(w.remaining_blink_ms(30.).is_some());
        assert_eq!(w.remaining_blink_ms(32.), None);
        w.event(Event::Clear, 32.);
        assert_eq!(w.remaining_blink_ms(32.), None);
    }
    #[test]
    fn normal_notifications_and_badge_decreases_are_quiet() {
        let mut w = Watch::default();
        w.suppress(2.);
        assert!(!w.event(Event::Attention, 3.));
        assert!(!w.event(Event::Attention, 12.));
        w.event(Event::Clear, 13.);
        assert!(w.event(Event::Count(2), 14.));
        assert!(!w.event(Event::Count(2), 21.));
        assert!(!w.event(Event::Count(1), 22.));
        assert!(w.event(Event::Count(3), 23.));
    }

    #[test]
    fn owner_exit_resets_the_burst() {
        let mut inbox = Inbox::default();
        inbox.owners.insert(":1.2".into(), Some(Client::Wechat));
        inbox.event(Client::Wechat, Event::Icon, 1.);
        inbox.event(Client::Wechat, Event::Icon, 1.4);
        assert!(inbox.forget(":1.2"));
        assert!(!inbox.event(Client::Wechat, Event::Icon, 1.8));
        assert_eq!(sender(std::process::id()), None);
    }
}
