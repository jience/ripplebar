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
            && ((a.tools.hub.compact_timer() && x > CX + 31.)
                || a.ui
                    .motion
                    .shape
                    .card_at(x, y)
                    .is_some_and(|c| c.part == Part::Focus));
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
        let start_y = y;
        let (x, y) = a.coords(x, y);
        let Some(hit) = a.hit(x, y).or_else(|| {
            a.ui.edge_panel_at(a.mode, x, y)
                .then_some(Hit::Tool(Action::Hold))
        }) else {
            return;
        };
        let track = a.press_target(hit);
        a.press = Some(Press {
            start,
            start_y,
            hit,
            track: track.cloned(),
        });
        a.tools.hub.style.clicked = Some((x, y, now()));
        if let Hit::Seek(f) = hit {
            a.ui.drag = Some(f);
        } else if let Hit::Volume(f) = hit {
            a.ui.volume_drag = Some(f);
        }
        a.wake();
    });
}
pub(super) unsafe extern "C" fn drag(_: Ptr, dx: f64, dy: f64, _: Ptr) {
    with(|a| {
        if let Some(p) = &a.press {
            if let Hit::Tool(Action::Launch(i)) = p.hit {
                let (x, y) = a.coords(p.start + dx, p.start_y + dy);
                if dx.hypot(dy) >= 8. {
                    if let Some((lx, ly)) = a.ui.motion.shape.panel_coords(x, y) {
                        a.tools.launcher.drag = Some((i, lx, ly));
                        a.wake();
                    }
                }
                return;
            }
            if matches!(p.hit, Hit::Seek(_)) {
                a.ui.drag = Some(a.seek_at(p.start + dx));
                a.wake();
            } else if matches!(p.hit, Hit::Volume(_)) {
                a.ui.volume_drag =
                    a.ui.motion
                        .shape
                        .volume_fraction(a.mode, a.coords(p.start + dx, 0.).0);
                a.wake();
            }
        }
    });
}
pub(super) unsafe extern "C" fn end(_: Ptr, dx: f64, dy: f64, _: Ptr) {
    with(|a| {
        let moved = a.tools.launcher.drag.take().is_some();
        let Some(p) = a.press.take() else {
            return;
        };
        a.ui.stop_drag();
        if let Hit::Tool(Action::Launch(from)) = p.hit {
            let (x, y) = a.coords(p.start + dx, p.start_y + dy);
            if let Some(Hit::Tool(Action::Launch(to))) = a.hit(x, y) {
                if moved || dx.hypot(dy) >= 8. {
                    if let Some(ids) = a.tools.launcher.reorder(from, to) {
                        bus::desktop(a.conn, "launcher-order", &ids);
                    }
                } else if from == to {
                    a.tool_action(Action::Launch(from));
                }
            }
            a.wake();
            return;
        }
        let action = if matches!(p.hit, Hit::Seek(_)) {
            Hit::Seek(a.seek_at(p.start + dx))
        } else if matches!(p.hit, Hit::Volume(_)) {
            let Some(f) =
                a.ui.motion
                    .shape
                    .volume_fraction(a.mode, a.coords(p.start + dx, 0.).0)
            else {
                return;
            };
            Hit::Volume(f)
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
        a.tools.launcher.drag = None;
        a.press = None;
        a.ui.stop_drag();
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
                start_y: y,
                hit: Hit::Toggle,
                track: Some(track.clone()),
            };
            a.act(p, Hit::Toggle);
        }
    });
}
pub(super) unsafe extern "C" fn secondary_click(_: Ptr, _: i32, x: f64, y: f64, _: Ptr) {
    with(|a| {
        if let Some(client) = a
            .chat_client()
            .filter(|_| matches!(a.mode, Mode::ChatBadge | Mode::Notice))
        {
            a.chat.dismiss(client, now());
            a.clear_light(client);
            a.refresh_chat();
            return;
        }
        if a.ui.notice.is_none()
            && a.ui.indicator.is_none()
            && (a.ui.demo.is_none() || a.ui.panel.is_some())
        {
            let (x, y) = a.coords(x, y);
            a.panel(if a.ui.right_click_closes_panel(a.mode, x, y) {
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
