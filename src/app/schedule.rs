//! Unread pulses and ambient weather need only a paint. Keep transitions and
//! playing media on GTK's frame clock without running the input/IPC loop for a glow.
use super::*;
use crate::hub::Hub;

const GLOW_MS: u32 = 50;

#[cfg(test)]
mod deadlines;

// Absolute monotonic times keep repeated metadata and configuration updates
// from extending a pause. Only the earliest outstanding change owns a source.
#[derive(Default)]
pub(super) struct WakeTimer(Option<(f64, u32)>);

impl WakeTimer {
    fn set(&mut self, deadline: Option<f64>) {
        if self.0.map(|(at, _)| at) == deadline {
            return;
        }
        if let Some((_, id)) = self.0.take() {
            unsafe { g_source_remove(id) };
        }
        if let Some(at) = deadline {
            let ms = ((at - now()) * 1_000.).ceil().max(1.) as u32;
            let id = unsafe { g_timeout_add(ms, wake_at_deadline, NIL) };
            self.0 = Some((at, id));
        }
    }
}

unsafe extern "C" fn wake_at_deadline(_: Ptr) -> i32 {
    with(|a| {
        // Re-evaluate the model on GTK's clock. An intervening input may
        // already have changed the player, pointer or visible surface.
        a.wake_timer.0 = None;
        a.wake();
    });
    0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Redraw {
    Idle,
    Glow,
    Frame,
}

fn next(ui: &Ui, hub: &Hub, mode: Mode, animate: bool, moving: bool, t: f64) -> Redraw {
    if moving {
        return Redraw::Frame;
    }
    let s = &hub.style;
    if !ui.allowed || !animate || !ui.prefs.animate || s.lite || ui.motion.shape.h <= 0. {
        return Redraw::Idle;
    }
    if (t - s.cover_at) * s.speed < 0.30
        || s.hovered.is_some() && (t - s.hover_at) * s.speed < 0.14
        || s.clicked.is_some_and(|(_, _, a)| t - a < 0.25)
        || t - s.added < 0.4
        || hub.toast.as_ref().is_some_and(|v| v.3 - t > 3.7)
    {
        Redraw::Frame
    } else if !hub.sharing
        && ((mode == Mode::Panel(Panel::Weather)
            && hub.more_cursor.is_none()
            && hub.weather.needs_animation())
            || (!matches!(ui.motion.shape.layout, Layout::Pair(_))
                && (mode == Mode::ChatBadge || hub.reminders.latest().is_some())))
    {
        Redraw::Glow
    } else {
        Redraw::Idle
    }
}

impl App {
    pub(super) fn stop_redraw_timers(&mut self) {
        self.wake_timer.set(None);
        self.stop_glow_timer();
    }

    fn stop_glow_timer(&mut self) {
        if self.glow_timer != 0 {
            unsafe {
                g_source_remove(self.glow_timer);
            }
            self.glow_timer = 0;
        }
    }

    pub(super) fn schedule_redraw(&mut self, moving: bool, at: f64) -> bool {
        let redraw = next(
            &self.ui,
            &self.tools.hub,
            self.mode,
            self.animate,
            moving,
            at,
        );
        if redraw == Redraw::Glow {
            if self.glow_timer == 0 {
                self.glow_timer = unsafe { g_timeout_add(GLOW_MS, glow, NIL) };
            }
        } else {
            self.stop_glow_timer();
        }
        self.ticking = redraw == Redraw::Frame;
        self.wake_timer.set(if self.ticking {
            None
        } else {
            self.ui.wake_deadline(self.mode, at)
        });
        self.ticking
    }
}

unsafe extern "C" fn glow(_: Ptr) -> i32 {
    let mut keep = false;
    with(|a| {
        // GTK can suspend its frame clock when the window is hidden. Recheck
        // eligibility here rather than depending on another frame to cancel us.
        if !a.ticking && next(&a.ui, &a.tools.hub, a.mode, a.animate, false, now()) == Redraw::Glow
        {
            unsafe { gtk_widget_queue_draw(a.area) };
            keep = true;
        } else {
            a.glow_timer = 0;
        }
    });
    keep as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::Theme;

    // Excludes one-off input, data refresh and the first paint. The result is
    // a schedule, not a measurement of the compositor or real display FPS.
    fn steady(ui: &mut Ui, hub: &Hub) -> Redraw {
        ui.update_view(10., false, Some(hub));
        let (mode, moving) = ui.update_view(11., true, Some(hub));
        next(ui, hub, mode, true, moving, 11.)
    }

    #[test]
    fn frame_schedule_for_steady_windows() {
        let mut ui = Ui {
            allowed: true,
            ..Ui::default()
        };
        let mut hub = Hub::default();
        let report = |name, redraw| {
            let per_minute = |hz: u32| match redraw {
                Redraw::Idle => 0,
                Redraw::Glow => 60_000 / GLOW_MS,
                Redraw::Frame => 60 * hz,
            };
            println!(
                "{name}: {redraw:?}, scheduled paints/min at 60/120 Hz: {}/{}",
                per_minute(60),
                per_minute(120)
            );
            redraw
        };
        assert_eq!(report("hidden", steady(&mut ui, &hub)), Redraw::Idle);
        hub.style.theme = Theme::Liquid;
        ui.edge_hover(true, 0., 10., false);
        assert_eq!(report("edge panel", steady(&mut ui, &hub)), Redraw::Idle);
        ui.clock.cancel_edge();
        hub.style.theme = Theme::Glass;
        ui.panel = Some(Panel::Usage);
        assert_eq!(report("static glass", steady(&mut ui, &hub)), Redraw::Idle);
        hub.reminders.lights = true;
        hub.reminders.mark(Client::Wechat, 0);
        assert_eq!(
            report("glass + unread", steady(&mut ui, &hub)),
            Redraw::Glow
        );
        hub.style.lite = true;
        assert_eq!(
            report("reduced motion", steady(&mut ui, &hub)),
            Redraw::Idle
        );
        hub.style.lite = false;
        ui.panel = None;
        ui.unread = Some(Client::Wechat);
        assert_eq!(report("unread badge", steady(&mut ui, &hub)), Redraw::Glow);
        ui.prefs.inline = true;
        assert_eq!(report("inline lamp", steady(&mut ui, &hub)), Redraw::Idle);
        ui.preview(true, 10.);
        ui.toggle_pin(10.);
        hub.style.spectrum_enabled = true;
        assert_eq!(
            report("playing spectrum", steady(&mut ui, &hub)),
            Redraw::Frame
        );
    }

    #[test]
    fn weather_repaints_only_on_the_visible_animated_overview() {
        let mut ui = Ui {
            allowed: true,
            panel: Some(Panel::Weather),
            ..Default::default()
        };
        let mut hub = Hub::default();
        hub.weather.configure(true, false);
        hub.weather.motion = true;
        assert_eq!(steady(&mut ui, &hub), Redraw::Idle);
        hub.weather.status = crate::weather::Status::Ok;
        hub.weather.report = Some(Default::default());
        assert_eq!(steady(&mut ui, &hub), Redraw::Glow);
        hub.weather.page = 1;
        assert_eq!(steady(&mut ui, &hub), Redraw::Idle);
        hub.weather.page = 0;
        hub.more_cursor = Some(0);
        assert_eq!(steady(&mut ui, &hub), Redraw::Idle);
        hub.more_cursor = None;
        hub.style.lite = true;
        assert_eq!(steady(&mut ui, &hub), Redraw::Idle);
        hub.style.lite = false;
        hub.sharing = true;
        assert_eq!(steady(&mut ui, &hub), Redraw::Idle);
        hub.sharing = false;
        hub.weather.motion = false;
        assert_eq!(steady(&mut ui, &hub), Redraw::Idle);
        hub.weather.motion = true;
        ui.panel = None;
        ui.live = Some(Panel::Weather);
        assert_eq!(steady(&mut ui, &hub), Redraw::Idle);
        ui.live = None;
        assert_eq!(steady(&mut ui, &hub), Redraw::Idle);
    }

    #[test]
    fn transitions_take_priority_over_glow_and_unread_clears() {
        let mut ui = Ui {
            allowed: true,
            panel: Some(Panel::Files),
            ..Ui::default()
        };
        let mut hub = Hub::default();
        hub.reminders.lights = true;
        hub.reminders.mark(Client::DingTalk, 0);
        assert_eq!(steady(&mut ui, &hub), Redraw::Glow);
        hub.style.clicked = Some((130., 173., 10.95));
        assert_eq!(steady(&mut ui, &hub), Redraw::Frame);
        hub.style.clicked = None;
        assert_eq!(
            next(&ui, &hub, Mode::Panel(Panel::Files), false, false, 11.),
            Redraw::Idle
        );
        hub.sharing = true;
        assert_eq!(steady(&mut ui, &hub), Redraw::Idle);
        hub.sharing = false;
        ui.allowed = false;
        assert_eq!(steady(&mut ui, &hub), Redraw::Idle);
        ui.allowed = true;
        hub.reminders.clear();
        assert_eq!(steady(&mut ui, &hub), Redraw::Idle);
    }
}
