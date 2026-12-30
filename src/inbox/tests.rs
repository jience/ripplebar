use super::{Command::*, Screen::*, *};
use crate::{chat::Client::*, model::Notice, tools::Panel};

fn active() -> Hub {
    Hub {
        history_enabled: true,
        at: 1000,
        ..Default::default()
    }
}

fn check_targets(h: &Hub) {
    let v = h.inbox_view();
    let mut actions = Vec::new();
    for (i, item) in v.items.iter().enumerate() {
        let (x, y, w, height) = item.rect;
        assert!(x >= 80. && y >= 42. && x + w <= 432. && y + height <= 214.);
        let hit = Some(Action::Inbox(item.command));
        assert_eq!(h.hit(Panel::Inbox, x + w * 0.5, y + height * 0.5), hit);
        assert!(v.description(i).is_some_and(|s| !s.is_empty()));
        assert!(!actions.contains(&item.command));
        actions.push(item.command);
    }
}

#[test]
fn same_title_across_apps_keeps_distinct_groups_and_bodies() {
    let mut h = active();
    h.record_app("chat\tChat", "Team\tHello", 100);
    h.record_app("mail\tMail", "Team\tHello", 101);
    h.record_app("chat\tChat", "Team\tFollow up", 102);
    h.record_app("CHAT\tChat", "  Team\t  Hello  ", 109);
    h.record_app("invalid", "no fields", 110);
    assert_eq!(h.inbox.entries.len(), 3);
    let v = h.inbox_view();
    assert_eq!(v.items[0].title, "Chat");
    assert_eq!(v.items[1].title, "Mail");
    assert!(v.items[0].meta.starts_with("×2"));
    check_targets(&h);
    h.manage_inbox(v.items[0].command, 109);
    let v = h.inbox_view();
    assert_eq!(v.items[0].sub, "Follow up");
    assert_eq!(v.items[1].sub, "Hello");
    check_targets(&h);
    h.record_app("chat\tChat", "Team\tHello", 110);
    assert_eq!(h.inbox.entries.len(), 4);
    let id = h.inbox.entries[0].group;
    h.manage_inbox(Clear(Some(id)), 111);
    assert_eq!(h.inbox.screen, Apps);
    assert_eq!(h.inbox.entries.len(), 1);
    assert_eq!(h.inbox.entries[0].name, "Mail");
}

#[test]
fn tray_fallback_and_native_delivery_converge_in_either_order() {
    for native_first in [true, false] {
        let mut h = active();
        let native = |h: &mut Hub, t| h.record_app("wechat\tWeChat", "Team\tReal notification", t);
        h.record_tray(DingTalk, 10);
        if native_first {
            native(&mut h, 10);
            h.record_tray(Wechat, 16);
        } else {
            h.record_tray(Wechat, 10);
            native(&mut h, 16);
        }
        assert_eq!(h.inbox.entries.len(), 2);
        assert_eq!(h.inbox.entries[0].body, "Real notification");
        assert!(h.inbox.entries[1].tray);
        h.record_tray(Wechat, 29);
        assert_eq!(h.inbox.entries.len(), 3);
        h.record_app(
            "com.tencent.wechat\tWeChat",
            "Other\tAnother conversation",
            30,
        );
        assert_eq!(h.inbox.entries.len(), 3);
        assert_eq!(h.inbox.entries[0].group, h.inbox.entries[1].group);
        assert_eq!(h.inbox.entries[0].title, "Other");
    }
}

#[test]
fn notices_are_bounded_and_protected_before_entering_history() {
    let mut h = active();
    for t in 0..40 {
        h.record_app("app\tApp", &format!("Title\t{t}"), t);
    }
    assert_eq!(h.inbox.entries.len(), CAPACITY);
    assert!(h.inbox.expire(46, 10));
    assert!(!h.inbox.expire(46, 10));
    assert_eq!(h.inbox.entries.len(), 3);
    let body = "🌊".repeat(512);
    for suffix in ["a", "b"] {
        h.record_app("app\tApp", &format!("Title\t{body}{suffix}"), 47);
    }
    assert_eq!(h.inbox.entries.len(), 4);
    assert_eq!(h.inbox.entries[0].body, body);
    h.purge();
    h.privacy = true;
    h.record_app("app\tApp", "Sensitive title\tSensitive body", 48);
    h.privacy = false;
    let m = &h.inbox.entries[0];
    assert_eq!(m.title, "App");
    assert!(!m.body.contains("Sensitive"));
    assert!(!h.inbox_view().description(0).unwrap().contains("Sensitive"));
    h.purge();
    h.sharing = true;
    h.record_tray(Wechat, 49);
    h.record_app("app\tApp", "Title\tText", 50);
    assert!(h.inbox.entries.is_empty());
}

#[test]
fn apps_and_groups_have_independent_pages_and_stable_keyboard_selection() {
    let mut h = active();
    h.keyboard = true;
    for i in 0..5 {
        h.record_app("first\tFirst", &format!("First\t{i}"), 800 + i);
    }
    for i in 0..3 {
        h.record_app(&format!("app{i}\tOther{i}"), "Title\tText", 900 + i);
    }
    h.normalize_inbox();
    let selected = h.inbox_view().items[0].command;
    h.record_app("new\tNew", "Title\tText", 999);
    h.normalize_inbox();
    assert_eq!(h.cursor, 1);
    assert_eq!(h.inbox_view().items[h.cursor].command, selected);
    check_targets(&h);
    h.manage_inbox(Turn(1), 1000);
    assert_eq!(h.inbox_view().position(), "2/2");
    let first = h.inbox_view().items[1].command;
    h.manage_inbox(first, 1000);
    assert_eq!(h.inbox_view().position(), "1/2");
    assert_eq!(h.inbox_view().items[0].sub, "4");
    h.manage_inbox(Turn(1), 1000);
    assert_eq!(h.inbox_view().items[0].sub, "1");
    check_targets(&h);
    h.manage_inbox(Back, 1000);
    assert_eq!(h.inbox_view().position(), "2/2");
    assert_eq!(h.inbox_view().items[h.cursor].command, first);
    h.manage_inbox(first, 1000);
    h.inbox.expire(1000, 100);
    h.normalize_inbox();
    assert_eq!(h.inbox.screen, Apps);
    assert_eq!(h.cursor, 0);
    assert_eq!(h.inbox.page, 0);
}

#[test]
fn snoozes_can_be_changed_and_cancelled_without_enabling_history() {
    let mut h = Hub {
        at: 100,
        ..Default::default()
    };
    for i in 0..5 {
        h.reminders.schedule(
            Notice {
                title: format!("Reminder {i}"),
                ..Notice::demo()
            },
            5,
            100 + i,
            false,
        );
    }
    h.manage_inbox(Show(Later), 100);
    let id = h.reminders.pending()[1].id;
    let edit = Show(Edit(id));
    check_targets(&h);
    assert_eq!(h.inbox_view().items[1].command, edit);
    h.manage_inbox(edit, 100);
    check_targets(&h);
    let v = h.inbox_view();
    assert!(v.description(0).unwrap().contains("Reminder 1"));
    assert_eq!(v.items[2].command, Change(id, 30));
    h.manage_inbox(v.items[2].command, 100);
    assert_eq!(h.inbox_view().items[h.cursor].command, edit);
    assert_eq!(h.reminders.pending()[4].due, 1900);
    assert_eq!(h.inbox_view().position(), "2/2");
    h.manage_inbox(edit, 100);
    h.manage_inbox(Back, 100);
    assert_eq!(h.inbox_view().position(), "2/2");
    h.manage_inbox(edit, 100);
    h.manage_inbox(Cancel(id), 100);
    assert_eq!(h.reminders.pending().len(), 4);
    assert_eq!(h.reminders.next(), Some(400));
    assert!(h.inbox_view().feedback.is_some());
    h.at = 404;
    assert_eq!(h.inbox_view().items[0].meta, tr("等待提醒"));
    assert!(h.inbox_view().feedback.is_none());
}

#[test]
fn stale_controls_never_cancel_another_message_and_purge_preserves_the_queue() {
    let mut h = active();
    h.reminders.lights = true;
    h.reminders.mark(Wechat, 12);
    for m in [5, 10] {
        h.reminders.schedule(Notice::demo(), m, 1000, false);
    }
    h.record_tray(Wechat, 1000);
    h.manage_inbox(Clear(None), 1000);
    assert_eq!(h.reminders.count(Wechat), Some(12));
    assert_eq!(h.reminders.pending().len(), 2);
    let id = h.reminders.pending()[0].id;
    h.manage_inbox(Show(Edit(id)), 1000);
    let before = h.inbox_view();
    assert!(before.items.iter().any(|item| item.command == Cancel(id)));
    assert!(h.reminders.take_due(1300).is_some());
    h.normalize_inbox();
    assert_eq!(h.inbox.screen, Later);
    assert!(
        !h.inbox_view()
            .items
            .iter()
            .any(|item| item.command == Cancel(id))
    );
    h.manage_inbox(Cancel(id), 1300);
    assert_eq!(h.reminders.next(), Some(1600));
    h.purge();
    h.reminders.protect();
    assert!(h.reminders.latest().is_none());
    assert!(
        !h.inbox_view()
            .description(0)
            .unwrap()
            .contains(&Notice::demo().body)
    );
    assert_eq!(h.reminders.next(), Some(1600));
}
