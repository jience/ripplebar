use super::*;
use crate::{i18n::tr, reminders::REPLAY, usage};

impl App {
    pub(super) fn update_light(&mut self) {
        let current = self
            .tools
            .hub
            .reminders
            .latest()
            .filter(|_| self.ui.allowed && !self.tools.hub.sharing);
        self.ui.unread = current;
        if self.sent_light != current {
            let key = match current {
                Some(Client::Wechat) => "wechat",
                Some(Client::DingTalk) => "dingtalk",
                None => "",
            };
            bus::desktop(self.conn, "unread", key);
            self.sent_light = current;
            self.wake();
        }
    }
    pub(super) fn mark_unread(&mut self, client: Client, count: u32) {
        if self.ui.allowed && !self.tools.hub.sharing && !self.chat.hidden[client as usize] {
            let old = self.tools.hub.reminders.count(client);
            self.tools.hub.reminders.mark(client, count);
            self.update_light();
            if self.tools.hub.reminders.count(client) != old {
                self.wake();
            }
        }
    }
    pub(crate) fn clear_light(&mut self, client: Client) {
        self.tools.hub.reminders.clear_one(client);
        self.update_light();
    }
    pub(super) fn clear_chat_indicators(&mut self) {
        for client in chat::CLIENTS {
            if self.tools.hub.reminders.count(client).is_some() {
                self.chat.dismiss(client, now());
            }
        }
        self.tools.hub.reminders.clear();
        self.update_light();
        self.refresh_chat();
    }
    fn finish_replay(&mut self) {
        self.tools.hub.reminders.showing_until = None;
        if self.ui.notice.as_ref().is_some_and(|n| n.serial == REPLAY) {
            self.ui.notice = None;
            self.icon = None;
            self.press = None;
            self.refresh_chat();
            self.wake();
        }
    }
    pub(super) fn defer_notice(&mut self, serial: u32, minutes: u8) {
        let Some(note) = self
            .ui
            .notice
            .as_ref()
            .filter(|n| n.serial == serial && self.ui.allowed)
        else {
            return;
        };
        let client = note
            .client()
            .or_else(|| {
                self.native_chat
                    .filter(|(s, _)| *s == serial)
                    .map(|(_, c)| c)
            })
            .or_else(|| Client::from_icon(&note.icon));
        let tray = note.client().is_some();
        let hub = &mut self.tools.hub;
        let mut snapshot = note.clone();
        if let Some(c) = client {
            snapshot.icon = c.icon().into();
        }
        if !hub
            .reminders
            .schedule(snapshot, minutes, usage::now(), hub.sharing || hub.privacy)
        {
            self.ui.notice.as_mut().unwrap().body = tr("提醒队列已满").into();
            self.wake();
            return;
        }
        if let Some(c) = client {
            self.chat.dismiss(c, now());
            self.clear_light(c);
        }
        if !tray && serial != 0 && serial != REPLAY {
            bus::send(self.conn, c"Snooze", serial);
        }
        self.ack = None;
        self.native_chat = None;
        self.ui.notice = None;
        self.tools.hub.reminders.showing_until = None;
        self.icon = None;
        self.tools
            .hub
            .hint(tr("已延后"), &format!("{minutes} min"), Panel::Inbox, now());
        self.refresh_chat();
        self.wake();
    }
    pub(super) fn open_replay(&mut self) {
        let client = self
            .ui
            .notice
            .as_ref()
            .and_then(|n| Client::from_icon(&n.icon));
        self.finish_replay();
        if let Some(c) = client {
            self.clear_light(c);
            bus::open_chat(self.conn, c, self.chat.watch(c).item.as_ref());
        } else if self.ui.demo.is_none() {
            bus::desktop(self.conn, "calendar", "");
        }
    }
    pub(super) fn reminder_tick(&mut self, at: u64) {
        if let Some(until) = self.tools.hub.reminders.showing_until {
            if at >= until && !self.over_notification() && self.press.is_none() {
                self.finish_replay();
            }
            return;
        }
        if self.tools.hub.reminders.next().is_none_or(|due| at < due)
            || !self.ui.allowed
            || self.tools.hub.sharing
            || self.ui.notice.is_some()
            || self.ui.indicator.is_some()
            || self.press.is_some()
            || self.ui.drag.is_some()
            || !chat::global_banners()
        {
            return;
        }
        if let Some(note) = self.tools.hub.reminders.take_due(at) {
            if self.ui.panel == Some(Panel::Inbox) {
                self.reset_description();
            }
            self.icon = Art::icon(unsafe { gtk_widget_get_display(self.area) }, &note.icon);
            self.ui.notice = Some(note);
            self.ui.reset();
            self.wake();
        }
    }
}
