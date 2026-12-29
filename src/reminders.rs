//! Session-only deferred messages. Replays never use an expired Shell serial.
use crate::{chat::Client, i18n::tr, model::Notice};
pub const REPLAY: u32 = u32::MAX - 2;
pub const MINUTES: [u8; 3] = [5, 10, 30];
const CAPACITY: usize = 24;

impl Notice {
    pub fn stamp(&self) -> &'static str {
        tr(if self.serial == REPLAY {
            "再次提醒"
        } else {
            "刚刚"
        })
    }
}

#[derive(Default)]
pub struct Reminders {
    queue: Vec<(u64, Notice)>,
    pub showing_until: Option<u64>,
    // Zero is a tray or banner hint, not a guessed message count.
    signals: [Option<u32>; 2],
    latest: Option<Client>,
    pub lights: bool,
}

impl Reminders {
    pub fn next(&self) -> Option<u64> {
        self.queue.first().map(|e| e.0)
    }
    pub fn cancel(&mut self) {
        if !self.queue.is_empty() {
            self.queue.remove(0);
        }
    }
    pub fn schedule(&mut self, mut notice: Notice, minutes: u8, at: u64, redact: bool) -> bool {
        if !MINUTES.contains(&minutes) || self.queue.len() >= CAPACITY {
            return false;
        }
        notice.serial = REPLAY;
        if redact {
            hide(&mut notice);
        }
        let due = at.saturating_add(u64::from(minutes) * 60);
        let slot = self.queue.partition_point(|(t, _)| *t <= due);
        self.queue.insert(slot, (due, notice));
        true
    }
    pub fn protect(&mut self) {
        for (_, n) in &mut self.queue {
            hide(n);
        }
        self.clear();
    }
    pub fn take_due(&mut self, at: u64) -> Option<Notice> {
        if self.next()? > at {
            return None;
        }
        self.showing_until = Some(at.saturating_add(10));
        Some(self.queue.remove(0).1)
    }
    pub fn mark(&mut self, c: Client, count: u32) {
        if !self.lights {
            return;
        }
        let slot = &mut self.signals[c as usize];
        *slot = Some(if count > 0 { count } else { slot.unwrap_or(0) });
        self.latest = Some(c);
    }
    pub fn clear_one(&mut self, c: Client) {
        self.signals[c as usize] = None;
        if self.latest == Some(c) {
            self.latest = crate::chat::CLIENTS
                .into_iter()
                .find(|x| self.signals[*x as usize].is_some());
        }
    }
    pub fn clear(&mut self) {
        self.signals = [None; 2];
        self.latest = None;
    }
    pub fn latest(&self) -> Option<Client> {
        self.latest.filter(|_| self.lights)
    }
    pub fn count(&self, client: Client) -> Option<u32> {
        self.signals[client as usize]
    }
    pub fn summary(&self) -> String {
        crate::chat::CLIENTS
            .iter()
            .filter_map(|&c| {
                self.count(c).map(|n| {
                    if n == 0 {
                        c.name().to_string()
                    } else {
                        format!("{} {n}", c.name())
                    }
                })
            })
            .collect::<Vec<_>>()
            .join(" · ")
    }
}

pub fn hide(notice: &mut Notice) {
    notice.title = tr("再次提醒").into();
    notice.body = tr("消息已隐藏").into();
    notice.icon.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_due_items_are_taken_and_replays_have_no_external_action() {
        let mut r = Reminders::default();
        assert!(!r.schedule(Notice::demo(), 0, 10, false));
        for m in [30, 5, 10] {
            assert!(r.schedule(Notice::demo(), m, 10, false));
        }
        assert!(r.take_due(309).is_none());
        let n = r.take_due(310).unwrap();
        assert_eq!(n.serial, REPLAY);
        assert!(n.client().is_none());
        assert_eq!(r.next(), Some(610));
        r.cancel();
        assert_eq!(r.next(), Some(1810));
        r.protect();
        let hidden = r.take_due(1810).unwrap();
        assert!(hidden.icon.is_empty());
        assert_ne!(hidden.body, Notice::demo().body);
    }
    #[test]
    fn repeated_tray_signals_never_become_fake_counts() {
        let mut r = Reminders {
            lights: true,
            ..Default::default()
        };
        for _ in 0..50 {
            r.mark(Client::Wechat, 0);
        }
        assert_eq!(r.count(Client::Wechat), Some(0));
        r.mark(Client::DingTalk, 8);
        assert_eq!(r.latest(), Some(Client::DingTalk));
        r.clear_one(Client::DingTalk);
        assert_eq!(r.latest(), Some(Client::Wechat));
        r.protect();
        assert_eq!(r.latest(), None);
    }
}
