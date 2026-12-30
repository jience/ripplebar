use super::*;
use crate::{
    chat::Client,
    hub::Hub,
    inbox::{Command, Kind, Screen},
    tools::Action,
};

const MINT: Rgb = (0.46, 0.92, 0.78);
const LILAC: Rgb = (0.75, 0.68, 1.);
const CORAL: Rgb = (1., 0.60, 0.57);

impl View<'_> {
    pub(super) fn inbox_panel(&self, c: &Canvas) {
        let h = &self.tools.hub;
        let view = h.inbox_view();
        let later = matches!(view.screen, Screen::Later | Screen::Edit(_));
        let accent = if later { AMBER } else { BLUE };
        if let Some(label) = view.feedback {
            c.color(MINT, 1.);
            c.label(label, (299., 55., 127.), 11., true, 2);
        }
        if !view.empty.is_empty() {
            c.color(accent, 0.95);
            c.symbol(if later { Panel::Focus } else { Panel::Inbox }, CX, 94.);
            c.color(WHITE, 0.88);
            c.centered(&view.empty, CX, 121., 336., 13., true);
            if !later {
                c.color(MINT, 0.94);
                c.centered(&h.reminders.summary(), CX, 145., 320., 12., true);
            }
        }
        if let Some((title, body, time)) = &view.detail {
            c.color(WHITE, 0.065);
            c.fill_box(81., 74., 350., 55., 14.);
            c.color(WHITE, 1.);
            c.text(title, 94., 91., 231., 13.5, true);
            c.color(DIM, 1.);
            c.text(body, 94., 112., 325., 11.5, false);
            c.color(AMBER, 1.);
            c.label(time, (330., 91., 88.), 13., true, 2);
            c.label(tr("调整提醒"), (307., 55., 117.), 11., true, 2);
        }
        for (index, item) in view.items.iter().enumerate() {
            let hot = self.hot == Some(Hit::Tool(Action::Inbox(item.command)))
                || (h.keyboard && h.cursor == index);
            let (x, y, w, height) = item.rect;
            let (cx, cy) = (x + w / 2., y + height / 2.);
            match item.kind {
                Kind::Tab(active) => {
                    let color = if item.command == Command::Show(Screen::Later) {
                        AMBER
                    } else {
                        BLUE
                    };
                    c.color(
                        color,
                        if hot {
                            0.27
                        } else if active {
                            0.16
                        } else {
                            0.035
                        },
                    );
                    c.pill(x, y, w, height);
                    c.color(if active || hot { color } else { DIM }, 1.);
                    c.centered(&item.title, cx, cy, w - 6., 11.5, true);
                }
                Kind::Link => {
                    if hot {
                        c.color(accent, 0.16);
                        c.pill(x, y, w, height);
                    }
                    if item.command == Command::Indicators {
                        c.color(if hot { WHITE } else { DIM }, 1.);
                        c.label(&item.title, (x + 3., cy, w - 9.), 11., true, 2);
                    } else {
                        c.color(accent, 1.);
                        c.text(&item.title, x + 6., cy, w - 12., 13., true);
                    }
                }
                Kind::Row => {
                    let tint = if later {
                        AMBER
                    } else if item.title == tr("微信") {
                        MINT
                    } else if item.title == tr("钉钉") {
                        BLUE
                    } else {
                        LILAC
                    };
                    c.color(
                        if hot { tint } else { WHITE },
                        if hot { 0.15 } else { 0.063 },
                    );
                    c.fill_box(x, y, w, height, 11.);
                    let left = if view.screen == Screen::Apps {
                        c.color(tint, 0.16);
                        c.pill(x + 7., cy - 11., 22., 22.);
                        c.color(tint, 1.);
                        let letter = item
                            .title
                            .chars()
                            .next()
                            .unwrap_or('•')
                            .to_uppercase()
                            .to_string();
                        c.centered(&letter, x + 18., cy, 19., 12., true);
                        x + 37.
                    } else {
                        c.color(tint, 0.72);
                        c.pill(x + 8., cy - 7., 2.6, 14.);
                        x + 17.
                    };
                    c.color(WHITE, 1.);
                    c.text(&item.title, left, cy - 6., x + w - left - 100., 11.6, true);
                    c.color(DIM, 1.);
                    c.text(&item.sub, left, cy + 6.7, x + w - left - 35., 10.4, false);
                    c.color(tint, 1.);
                    c.label(&item.meta, (x + w - 107., cy - 5., 81.), 10.8, true, 2);
                    c.color(WHITE, 0.5);
                    c.centered("›", x + w - 13., cy, 15., 15., false);
                }
                Kind::Button | Kind::Destructive => {
                    let tint = if matches!(item.kind, Kind::Destructive) {
                        CORAL
                    } else {
                        accent
                    };
                    c.color(tint, if hot { 0.23 } else { 0.10 });
                    c.pill(x, y, w, height);
                    c.color(if hot { WHITE } else { tint }, 1.);
                    c.centered(
                        &item.title,
                        cx,
                        cy,
                        w - 10.,
                        if w < 50. { 18. } else { 12. },
                        true,
                    );
                }
            }
        }
        if !matches!(view.screen, Screen::Edit(_)) {
            c.color(DIM, 1.);
            c.centered(&view.position(), 372., 193., 42., 11., true);
        }
    }
}

pub(super) fn demo(h: &mut Hub, scene: &str) {
    h.history_enabled = true;
    h.inbox.clear();
    h.inbox.reset();
    h.reminders = Default::default();
    h.reminders.lights = true;
    h.reminders.mark(Client::Wechat, 0);
    h.at = 10_000;
    for (key, app, title, body, age) in [
        ("wechat", "微信", "项目群", "有新的群消息", 600),
        ("files", "文件", "文件", "文件传输完成", 480),
        ("wechat", "微信", "项目群", "文件传输完成", 315),
        (
            "dingtalk",
            "钉钉",
            "设计评审",
            "周会将在 10 分钟后开始",
            126,
        ),
        ("wechat", "微信", "项目群", "设计稿已更新", 28),
    ] {
        h.record(key, tr(app), tr(title), tr(body), h.at - age, false);
    }
    for (title, body, mins, age) in [
        ("项目群", "设计稿已更新", 5, 42),
        ("设计评审", "周会将在 10 分钟后开始", 10, 93),
        ("文件", "文件传输完成", 30, 170),
    ] {
        h.reminders.schedule(
            Notice {
                title: tr(title).into(),
                body: tr(body).into(),
                ..Default::default()
            },
            mins,
            h.at - age,
            false,
        );
    }
    if scene == "inbox-later" || scene == "inbox-edit" {
        h.inbox.screen = Screen::Later;
    }
    if scene == "inbox-group" || scene == "inbox-edit" {
        let cmd = h.inbox_view().items[0].command;
        h.manage_inbox(cmd, h.at);
    }
}
