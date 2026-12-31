use super::*;
fn pause(ui: &mut Ui, at: f64) {
    ui.players.update(
        Track {
            playing: false,
            paused: true,
            ..Track::demo()
        },
        at,
    );
}

#[test]
fn playback_pause_frame_count() {
    let mut total = 0;
    for hz in [60, 120] {
        for (inline, animate) in [(true, true), (false, true), (true, false), (false, false)] {
            let mut ui = Ui {
                allowed: true,
                ..Ui::default()
            };
            let hub = Hub::default();
            ui.prefs.inline = inline;
            ui.prefs.animate = animate;
            ui.players.update(Track::demo(), 2.);
            ui.update_view(2., false, Some(&hub));
            let (mode, active) = ui.update_view(3., true, Some(&hub));
            assert_eq!(
                next(&ui, &hub, mode, true, active, 3.) == Redraw::Frame,
                !inline && animate
            );
            pause(&mut ui, 4.);
            let mut count = 0;
            for tick in 0..5 * hz {
                let t = 4. + tick as f64 / hz as f64;
                let (mode, active) = ui.update_view(t, true, Some(&hub));
                assert_eq!(mode, Mode::Compact);
                count += usize::from(next(&ui, &hub, mode, true, active, t) == Redraw::Frame);
            }
            println!(
                "{hz} Hz, inline={inline}, animate={animate}: {count} continuous frame requests during 5 s pause"
            );
            assert_eq!(ui.update_view(9., true, Some(&hub)).0, Mode::Hidden);
            total += count;
        }
    }
    assert_eq!(total, 0);
}

fn player() -> Ui {
    let mut ui = Ui {
        allowed: true,
        ..Ui::default()
    };
    ui.players.update(Track::demo(), 1.);
    ui
}

#[test]
fn playback_pause_wakes_once_at_original_expiry_and_resumes_on_input() {
    let hub = Hub::default();
    let mut ui = player();
    ui.prefs.inline = true;
    pause(&mut ui, 2.);
    for t in [2., 2.04, 4., 6.999] {
        pause(&mut ui, t);
        let (mode, active) = ui.update_view(t, true, Some(&hub));
        assert_eq!(next(&ui, &hub, mode, true, active, t), Redraw::Idle);
        assert_eq!(ui.wake_deadline(mode, t), Some(7.));
    }
    assert_eq!(ui.update_view(7., true, Some(&hub)), (Mode::Hidden, false));
    assert_eq!(ui.wake_deadline(Mode::Hidden, 7.), None);

    ui.players.update(Track::demo(), 8.);
    pause(&mut ui, 9.);
    assert_eq!(ui.wake_deadline(Mode::Compact, 10.), Some(14.));
    ui.players.update(Track::demo(), 10.);
    assert_eq!(ui.wake_deadline(Mode::Compact, 10.), None);
    assert_eq!(ui.update_view(14., true, Some(&hub)).0, Mode::Compact);
    pause(&mut ui, 15.);
    ui.players.remove("demo");
    assert_eq!(ui.wake_deadline(Mode::Hidden, 15.), None);
}

#[test]
fn paused_player_selection_and_companion_do_not_keep_frames_alive() {
    let mut ui = player();
    let hub = Hub::default();
    let mut other = Track {
        owner: "other".into(),
        ..Track::demo()
    };
    ui.players.update(other.clone(), 1.5);
    other.playing = false;
    other.paused = true;
    ui.players.update(other, 2.);
    // The playing owner has priority until it pauses. Then the more recently
    // started player expires first and exposes the second paused player.
    assert_eq!(ui.wake_deadline(Mode::Compact, 2.), None);
    pause(&mut ui, 3.);
    ui.panel = Some(Panel::Files);
    let mode = ui.update_view(4., false, Some(&hub)).0;
    assert_eq!(
        ui.motion.shape.layout,
        Layout::Pair(Pair::Tools(Panel::Files, Side::Music))
    );
    assert_eq!(ui.track(4.).unwrap().owner, "other");
    assert_eq!(ui.wake_deadline(mode, 4.), Some(7.));
    assert_eq!(ui.track(7.).unwrap().owner, "demo");
    assert_eq!(ui.wake_deadline(mode, 7.), Some(8.));
    ui.update_view(8., false, Some(&hub));
    assert_eq!(ui.motion.shape.layout, Layout::Standard);
    assert_eq!(ui.wake_deadline(mode, 8.), None);
}

#[test]
fn no_pause_timer_for_pinned_manual_demo_startup_or_lock() {
    let mut ui = Ui {
        allowed: true,
        ..Ui::default()
    };
    pause(&mut ui, 1.);
    assert_eq!(ui.wake_deadline(Mode::Hidden, 1.), None);
    ui.players.update(Track::demo(), 2.);
    pause(&mut ui, 3.);
    ui.toggle_pin(3.);
    assert_eq!(ui.wake_deadline(Mode::Expanded, 3.), None);
    ui.toggle_pin(3.);
    ui.players.chosen = Some("demo".into());
    // Unpinning still requests the usual collapse, never the pause expiry.
    assert_eq!(ui.wake_deadline(Mode::Expanded, 3.), Some(3.4));
    let mode = ui.update_view(3.4, false, None).0;
    assert_eq!(mode, Mode::Compact);
    assert_eq!(ui.wake_deadline(mode, 3.4), None);
    ui.players.chosen = None;
    ui.preview(true, 4.);
    assert_eq!(ui.wake_deadline(Mode::Compact, 4.), None);
    ui.preview(false, 5.);
    assert_eq!(ui.wake_deadline(Mode::Compact, 5.), Some(8.));
    ui.allowed = false;
    assert_eq!(ui.wake_deadline(Mode::Hidden, 5.), None);
}

#[test]
fn hover_waits_share_the_earliest_deadline_with_pause_and_glow() {
    let mut ui = player();
    let mut hub = Hub::default();
    pause(&mut ui, 2.);
    ui.update_view(2., false, Some(&hub));
    ui.pointer(true, 3.);
    let (mode, moving) = ui.update_view(3.149, true, Some(&hub));
    assert_eq!((mode, moving), (Mode::Compact, false));
    assert_eq!(ui.wake_deadline(mode, 3.149), Some(3.15));
    hub.reminders.lights = true;
    hub.reminders.mark(Client::Wechat, 0);
    assert_eq!(next(&ui, &hub, mode, true, moving, 3.149), Redraw::Glow);
    let (mode, moving) = ui.update_view(3.15, true, Some(&hub));
    assert_eq!(mode, Mode::Expanded);
    assert_eq!(next(&ui, &hub, mode, true, moving, 3.15), Redraw::Frame);
    ui.pointer(false, 4.);
    assert_eq!(ui.wake_deadline(mode, 4.), Some(4.4));
    ui.drag = Some(0.6);
    assert_eq!(ui.wake_deadline(mode, 4.), Some(7.));
    ui.stop_drag();
    assert_eq!(ui.update_view(4.4, false, Some(&hub)).0, Mode::Compact);
    ui.pointer(true, 6.95);
    assert_eq!(ui.wake_deadline(Mode::Compact, 6.95), Some(7.));
    assert_eq!(ui.update_view(7., false, Some(&hub)).0, Mode::Hidden);
}

#[test]
fn clock_and_secondary_edge_wait_for_gtk_handoff_then_sleep() {
    for edge in [false, true] {
        let mut ui = Ui {
            allowed: true,
            ..Ui::default()
        };
        let hub = Hub::default();
        ui.prefs.leave = 0.;
        ui.prefs.effect = Effect::None;
        if edge {
            ui.edge_hover(true, 0., 2., false);
            ui.edge_hover(false, 0., 3., false);
        } else {
            ui.clock_hover(true, 0., 2., false);
            ui.clock_hover(false, 0., 3., false);
        }
        let (mode, moving) = ui.update_view(3.01, false, Some(&hub));
        assert!(!moving && matches!(mode, Mode::Panel(_)));
        assert_eq!(ui.wake_deadline(mode, 3.01), Some(3.12));
        ui.pointer(true, 3.1);
        assert_eq!(ui.wake_deadline(mode, 3.1), None);
        ui.pointer(false, 4.);
        assert_eq!(ui.wake_deadline(mode, 4.), Some(4.12));
        assert_eq!(ui.update_view(4.12, false, Some(&hub)).0, Mode::Hidden);
    }
}

#[test]
fn glib_reuses_identical_deadlines_and_removes_cancelled_sources() {
    let mut timer = WakeTimer::default();
    let at = now() + 60.;
    timer.set(Some(at));
    let first = timer.0.unwrap();
    assert_ne!(first.1, 0);
    timer.set(Some(at));
    assert_eq!(timer.0, Some(first));
    timer.set(Some(at + 2.));
    assert_ne!(timer.0.unwrap().1, first.1);
    timer.set(None);
    timer.set(None);
    assert!(timer.0.is_none());
}
