use super::*;

pub(super) unsafe extern "C" fn motion(_: Ptr, x: f64, y: f64, _: Ptr) {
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
pub(super) unsafe extern "C" fn leave(_: Ptr, _: Ptr) {
    with(|a| {
        a.pointer = None;
        if a.ui.notice.is_some() {
            bus::desktop(a.conn, "hover", "off");
        }
        a.ui.pointer(false, now());
        a.wake();
    });
}
pub(super) unsafe extern "C" fn begin(_: Ptr, x: f64, y: f64, _: Ptr) {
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
pub(super) unsafe extern "C" fn drag(_: Ptr, dx: f64, _: f64, _: Ptr) {
    with(|a| {
        if let Some(p) = &a.press {
            if matches!(p.hit, Hit::Seek(_)) {
                a.ui.drag = Some(a.seek_at(p.start + dx));
                a.wake();
            }
        }
    });
}
pub(super) unsafe extern "C" fn end(_: Ptr, dx: f64, dy: f64, _: Ptr) {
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
pub(super) unsafe extern "C" fn cancel(_: Ptr, _: Ptr, _: Ptr) {
    with(|a| {
        a.press = None;
        a.ui.drag = None;
        a.wake();
    });
}
pub(super) unsafe extern "C" fn middle_click(_: Ptr, clicks: i32, x: f64, y: f64, _: Ptr) {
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
pub(super) unsafe extern "C" fn demo_notice(_: Ptr, _: i32, _: f64, _: f64, _: Ptr) {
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
