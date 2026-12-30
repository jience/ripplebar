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

pub struct Pending {
    pub id: u64,
    pub due: u64,
    pub notice: Notice,
}

#[derive(Default)]
pub struct Reminders {
    queue: Vec<Pending>,
    last_id: u64,
    pub showing_until: Option<u64>,
    // Zero is a tray or banner hint, not a guessed message count.
    signals: [Option<u32>; 2],
    latest: Option<Client>,
    pub lights: bool,
}

impl Reminders {
    pub fn pending(&self) -> &[Pending] {
        &self.queue
    }
    pub fn next(&self) -> Option<u64> {
        self.pending().first().map(|entry| entry.due)
    }
    pub fn cancel_id(&mut self, id: u64) -> bool {
        let Some(index) = self.queue.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.queue.remove(index);
        true
    }
    fn insert(&mut self, entry: Pending) {
        // Preserve arrival order for reminders due at the same instant.
        let slot = self.queue.partition_point(|other| other.due <= entry.due);
        self.queue.insert(slot, entry);
    }
    pub fn schedule(&mut self, mut notice: Notice, minutes: u8, at: u64, redact: bool) -> bool {
        let Some(due) = deadline(minutes, at) else {
            return false;
        };
        if self.queue.len() >= CAPACITY {
            return false;
        }
        // An old UI action must never target a new reminder in the same session.
        let Some(id) = self.last_id.checked_add(1) else {
            return false;
        };
        self.last_id = id;
        notice.serial = REPLAY;
        if redact {
            hide(&mut notice);
        }
        self.insert(Pending { id, due, notice });
        true
    }
    pub fn reschedule(&mut self, id: u64, minutes: u8, at: u64) -> bool {
        let Some(due) = deadline(minutes, at) else {
            return false;
        };
        let Some(index) = self.queue.iter().position(|entry| entry.id == id) else {
            return false;
        };
        if self.queue[index].due != due {
            let mut entry = self.queue.remove(index);
            entry.due = due;
            self.insert(entry);
        }
        true
    }
    pub fn protect(&mut self) {
        for entry in &mut self.queue {
            hide(&mut entry.notice);
        }
        self.clear();
    }
    pub fn take_due(&mut self, at: u64) -> Option<Notice> {
        if self.next()? > at {
            return None;
        }
        self.showing_until = Some(at.saturating_add(10));
        Some(self.queue.remove(0).notice)
    }
    pub fn mark(&mut self, c: Client, count: u32) {
        if !self.lights {
            return;
        }
        let slot = &mut self.signals[c as usize];
        *slot = Some(if count > 0 { count } else { slot.unwrap_or(0) });
        self.latest = Some(c);
    }
    // A falling badge count is a read receipt, never a new alert.
    pub fn decrease(&mut self, c: Client, count: u32) {
        if count == 0 {
            self.clear_one(c);
        } else if self.count(c).is_some_and(|old| count < old) {
            self.signals[c as usize] = Some(count);
        }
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

fn deadline(minutes: u8, at: u64) -> Option<u64> {
    MINUTES
        .contains(&minutes)
        .then_some(at.saturating_add(u64::from(minutes) * 60))
}

pub fn hide(notice: &mut Notice) {
    notice.title = tr("再次提醒").into();
    notice.body = tr("消息已隐藏").into();
    notice.icon = String::new();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slots(r: &Reminders) -> Vec<(u64, u64)> {
        r.pending().iter().map(|e| (e.id, e.due)).collect()
    }

    #[test]
    fn edits_follow_ids_across_reordering_and_equal_deadlines() {
        let mut r = Reminders::default();
        assert!(r.schedule(Notice::demo(), 10, 0, false));
        assert!(r.schedule(Notice::chat(Client::Wechat), 5, 300, false));
        assert!(r.schedule(Notice::chat(Client::DingTalk), 30, 0, false));
        let [a, b, c] = std::array::from_fn(|i| r.pending()[i].id);
        assert_eq!(slots(&r), [(a, 600), (b, 600), (c, 1800)]);
        assert!(r.reschedule(c, 5, 10));
        assert_eq!(slots(&r), [(c, 310), (a, 600), (b, 600)]);
        assert!(r.reschedule(c, 5, 300));
        assert!(r.reschedule(a, 5, 300));
        assert_eq!(slots(&r), [(a, 600), (b, 600), (c, 600)]);
        assert!(r.cancel_id(b));
        assert_eq!(slots(&r), [(a, 600), (c, 600)]);
        assert_eq!(r.take_due(600).unwrap().icon, Notice::demo().icon);
        assert_eq!(r.take_due(600).unwrap().icon, Client::DingTalk.icon());
    }

    #[test]
    fn full_queues_allow_edits_and_reject_stale_or_invalid_actions() {
        let mut r = Reminders::default();
        for _ in 0..CAPACITY {
            assert!(r.schedule(Notice::demo(), 5, 0, false));
        }
        let before = slots(&r);
        let id = before[0].0;
        assert!(!r.schedule(Notice::demo(), 5, 0, false));
        assert!(!r.cancel_id(0));
        assert!(!r.reschedule(0, 10, 0));
        assert!(!r.reschedule(id, 6, 0));
        assert_eq!(slots(&r), before);
        assert!(r.reschedule(id, 30, u64::MAX - 1));
        assert_eq!(slots(&r).last(), Some(&(id, u64::MAX)));
        assert!(r.cancel_id(id));
        assert!(r.schedule(Notice::demo(), 5, 0, false));
        assert!(!r.cancel_id(id));
        assert!(!r.reschedule(id, 5, 0));
        assert_eq!(r.pending().len(), CAPACITY);
    }

    #[test]
    fn lock_and_private_scheduling_redact_even_after_rescheduling_or_replay() {
        let mut r = Reminders::default();
        assert!(r.schedule(Notice::chat(Client::Wechat), 5, 0, false));
        assert!(r.schedule(Notice::demo(), 10, 0, false));
        let before = slots(&r);
        r.protect();
        assert_eq!(slots(&r), before);
        assert!(r.schedule(Notice::chat(Client::DingTalk), 5, 1, true));
        assert!(r.reschedule(before[0].0, 30, 10));
        for entry in r.pending() {
            assert_eq!(entry.notice.title, tr("再次提醒"));
            assert_eq!(entry.notice.body, tr("消息已隐藏"));
            assert!(entry.notice.icon.is_empty());
            assert_eq!(entry.notice.serial, REPLAY);
        }
        let replay = r.take_due(301).unwrap();
        assert!(r.schedule(replay, 5, 301, false));
        let again = &r.pending()[1].notice;
        assert_eq!(again.title, tr("再次提醒"));
        assert_eq!(again.body, tr("消息已隐藏"));
        assert!(again.icon.is_empty());
    }

    #[test]
    fn snoozing_a_replay_assigns_a_fresh_id_and_discards_the_shell_serial() {
        let mut r = Reminders::default();
        let notice = Notice {
            serial: 42,
            ..Notice::demo()
        };
        assert!(r.schedule(notice, 5, 20, false));
        let old_id = r.pending()[0].id;
        assert_eq!(r.pending()[0].notice.serial, REPLAY);
        let replay = r.take_due(320).unwrap();
        assert_eq!(r.showing_until, Some(330));
        assert_eq!(replay.serial, REPLAY);
        assert!(r.schedule(replay, 10, 320, false));
        assert!(!r.cancel_id(old_id));
        assert!(!r.reschedule(old_id, 5, 320));
        assert_eq!(r.next(), Some(920));
        assert_eq!(r.take_due(920).unwrap().serial, REPLAY);
        assert!(r.take_due(920).is_none());
    }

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
        assert!(r.cancel_id(r.pending()[0].id));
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

    #[test]
    fn badge_decreases_never_create_reorder_or_increase_indicators() {
        let mut r = Reminders {
            lights: true,
            ..Default::default()
        };
        r.mark(Client::Wechat, 7);
        r.mark(Client::DingTalk, 0);
        r.decrease(Client::Wechat, 3);
        r.decrease(Client::Wechat, 5);
        r.decrease(Client::DingTalk, 2);
        assert_eq!(r.count(Client::Wechat), Some(3));
        assert_eq!(r.count(Client::DingTalk), Some(0));
        assert_eq!(r.latest(), Some(Client::DingTalk));
        r.decrease(Client::DingTalk, 0);
        assert_eq!(r.latest(), Some(Client::Wechat));
        assert_eq!(r.count(Client::DingTalk), None);
        r.decrease(Client::Wechat, 0);
        r.decrease(Client::Wechat, 1);
        assert_eq!(r.count(Client::Wechat), None);
        assert_eq!(r.latest(), None);
    }
}
