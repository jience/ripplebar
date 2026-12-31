use super::*;
use crate::{chat::Client, tools::Action};

impl View<'_> {
    pub(super) fn notice_text(&self, c: &Canvas, n: &Notice, width: f64) {
        let left = 19. - width / 2. + CX;
        let color = self.icon.map_or(BLUE, |i| i.color);
        c.glow(
            left + 20.,
            33.,
            78.,
            color,
            self.glow * 0.8 * self.shape.opacity,
        );
        let picture = if n.icon == "demo" {
            Picture::DemoMessage
        } else {
            Picture::Message
        };
        Canvas(c.0, false).picture(self.icon, left, 13., 40., picture);
        c.color(WHITE, 1.);
        c.text(&n.title, left + 53., 21., width - 154., 15., true);
        c.color(WHITE, 0.93);
        c.text(&n.body, left + 53., 44., width - 96., 14., false);
        c.color(DIM, 1.);
        c.label(n.stamp(), (CX + width / 2. - 80., 21., 59.), 11., false, 2);
    }

    pub(super) fn snooze_row(&self, c: &Canvas, note: &Notice) {
        for (minutes, x, y, width) in self.shape.snooze_buttons() {
            let hover = self.hot == Some(Hit::Tool(Action::Later(note.serial, minutes)));
            c.color(WHITE, if hover { 0.21 } else { 0.11 });
            c.fill_box(x - width / 2., y - 12., width, 24., 10.);
            let text = format!("{minutes} {}", tr("分钟后"));
            c.color(WHITE, 0.93);
            let cx = x - width / 2. + 14.;
            c.ring(cx, y, 5.5, 1., 1.2);
            c.stroke(&[(cx, y - 3.), (cx, y), (cx + 2.5, y + 1.)]);
            c.centered(&text, x + 7., y, width - 24., 11., true);
        }
    }
    pub(super) fn unread_glow(&self, c: &Canvas) {
        let Some(client) = self.tools.hub.reminders.latest() else {
            return;
        };
        let color = match client {
            Client::Wechat => (0.31, 1., 0.68),
            Client::DingTalk => (0.30, 0.70, 1.),
        };
        let pulse = if self.motion_enabled() {
            0.55 + 0.4 * (self.time * 2.15).sin()
        } else {
            0.68
        };
        let h = self.shape.h;
        c.glow(CX, h + 8., self.shape.w * 0.48, color, pulse * 0.36);
        c.color(color, pulse);
        c.pill(CX - self.shape.w * 0.27, h - 2.5, self.shape.w * 0.54, 2.4);
    }
}
