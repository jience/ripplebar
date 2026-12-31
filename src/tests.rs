use crate::model::*;
use crate::tools::{Action, Panel};

#[test]
fn weather_folds_into_the_clock_and_yields_to_playback() {
    let mut ui = active();
    ui.live = Some(Panel::Weather);
    ui.prefs.inline = true;
    assert_eq!(ui.update(0., false).0, Mode::Compact);
    ui.players.remove("demo");
    assert_eq!(ui.update(1., false).0, Mode::Live(Panel::Weather));
    assert_eq!(ui.motion.shape.h, 0.);
    ui.prefs.inline = false;
    assert_eq!(ui.update(2., false).0, Mode::Live(Panel::Weather));
    assert_eq!(ui.motion.shape.h, 42.);
    ui.clock_hover(true, 0., 2.5, false);
    assert_eq!(ui.update(2.6, false).0, Mode::Panel(Panel::Weather));
    let tools = crate::tools::Tools::default();
    assert_eq!(
        tools.hit(Panel::Weather, 125., 193.),
        Some(Action::Button(0))
    );
    assert_eq!(
        tools.hit(Panel::Weather, 365., 193.),
        Some(Action::Button(1))
    );
    ui.allowed = false;
    assert_eq!(ui.update(3., false).0, Mode::Hidden);
}

#[test]
fn one_row_has_no_second_hit_area_and_stacked_keeps_the_title() {
    let mut ui = active();
    ui.prefs.inline = true;
    assert_eq!(ui.update(0., true), (Mode::Compact, false));
    assert_eq!(ui.motion.shape.h, 0.);
    assert!(!ui.motion.shape.contains(CX, 1.));
    ui.prefs.inline = false;
    assert_eq!(ui.update(1., false).0, Mode::Compact);
    assert_eq!(ui.motion.shape.h, 40.);
    ui.players.remove("demo");
    ui.prefs.inline = true;
    ui.chat_badge = Some(crate::chat::Client::Wechat);
    assert_eq!(ui.update(1.2, false).0, Mode::ChatBadge);
    assert_eq!(ui.motion.shape.h, 0.);
    ui.clock_hover(true, 15., 1.5, true);
    ui.update(1.6, false);
    assert_eq!(ui.motion.shape.h, 40.);
}

#[test]
fn clock_to_player_handoff_uses_one_pulse_and_keeps_the_grace_period() {
    let mut ui = active();
    ui.prefs.inline = true;
    ui.prefs.scale = 1.2;
    ui.clock_hover(true, 48., 1., true);
    assert_eq!(ui.clock.pulse.unwrap().x, 40.);
    assert_eq!(ui.update(1.1, true).0, Mode::Expanded);
    ui.clock_hover(false, 0., 1.2, true);
    ui.pointer(true, 1.25);
    assert_eq!(ui.update(1.8, true).0, Mode::Expanded);
    ui.clock_hover(true, 0., 1.82, true);
    assert_eq!(ui.clock.pulse.unwrap().start, 1.);
    ui.clock_hover(false, 0., 1.9, true);
    ui.pointer(false, 2.);
    assert_eq!(ui.update(2.39, true).0, Mode::Expanded);
    assert!(ui.clock.pulse.is_none());
    assert_eq!(ui.update(2.41, true).0, Mode::Compact);
}

#[test]
fn idle_clock_does_not_pin_monitor_and_notifications_cancel_effects() {
    let mut ui = Ui {
        allowed: true,
        ..Default::default()
    };
    ui.clock_hover(true, 0., 2., true);
    assert_eq!(ui.update(2.05, true).0, Mode::Panel(Panel::Monitor));
    assert_eq!(ui.panel, None);
    ui.notice = Some(Notice::demo());
    assert_eq!(ui.update(2.1, true).0, Mode::Notice);
    assert!(!ui.clock.active() && ui.clock.pulse.is_none());
    ui.notice = None;
    assert_eq!(ui.update(2.2, true).0, Mode::Hidden);
    ui.prefs.animate = false;
    ui.clock_hover(true, 18., 3., true);
    assert!(ui.clock.pulse.is_none());
    assert_eq!(ui.update(3., true), (Mode::Panel(Panel::Monitor), false));
    ui.allowed = false;
    assert_eq!(ui.update(3.1, true), (Mode::Hidden, false));
}

#[test]
fn all_effects_fit_at_maximum_scale_and_stop_when_idle() {
    for effect in [
        Effect::Ripple,
        Effect::Aurora,
        Effect::Sparks,
        Effect::Jelly,
        Effect::None,
    ] {
        let mut ui = Ui {
            allowed: true,
            ..Default::default()
        };
        ui.prefs.effect = effect;
        ui.prefs.scale = MAX_SCALE;
        ui.clock_hover(true, 0., 1., true);
        for frame in 0..120 {
            let (_, alive) = ui.update(1. + frame as f64 / 60., true);
            let s = ui.motion.shape;
            assert!(s.h * MAX_SCALE <= HEIGHT as f64);
            assert!(s.half_width(0.) * MAX_SCALE <= SURFACE_WIDTH as f64 / 2.);
            assert!(s.half_width(0.) * 1.2 <= CX);
            if frame == 119 {
                assert!(!alive);
                assert!(ui.clock.pulse.is_none());
            }
        }
    }
    assert!(crate::draw::thumbnail(None, true).starts_with("iVBOR"));
}

#[test]
fn panels_yield_to_notices_and_restore_afterwards() {
    let mut ui = active();
    ui.panel = Some(Panel::Files);
    assert_eq!(ui.update(1., false), (Mode::Panel(Panel::Files), false));
    ui.notice = Some(Notice::demo());
    assert_eq!(ui.update(1.1, false).0, Mode::Notice);
    ui.notice = None;
    ui.panel = Some(Panel::Monitor);
    ui.show_indicator(level(31));
    assert_eq!(ui.update(1.2, false).0, Mode::Indicator);
    ui.clear_indicator(31);
    assert_eq!(ui.update(1.3, false).0, Mode::Panel(Panel::Monitor));
    ui.allowed = false;
    assert_eq!(ui.update(1.4, false), (Mode::Hidden, false));
}

#[test]
fn settings_apply_to_geometry_idle_and_hover() {
    let mut ui = active();
    ui.prefs.hover = 0.55;
    ui.prefs.animate = false;
    ui.prefs.middle = false;
    ui.prefs.radius = 39.;
    ui.pointer(true, 1.);
    assert_eq!(ui.update(1.4, true).0, Mode::Compact);
    assert!(ui.middle_click(Mode::Compact, 1.4).is_none());
    assert_eq!(ui.update(1.6, true).0, Mode::Expanded);
    assert_eq!(ui.motion.shape.radius, 39.);
    ui.players.remove("demo");
    ui.prefs.idle_monitor = true;
    assert_eq!(ui.update(2., true), (Mode::Summary, false));
    ui.prefs.idle_monitor = false;
    assert_eq!(ui.update(2.1, true), (Mode::Hidden, false));
    let mut t = crate::tools::Tools::default();
    assert_eq!(t.hit(Panel::Files, 302., 20.), Some(Action::More));
    t.hub.toggle_more(Panel::Files);
    assert_eq!(
        t.hit(Panel::Files, 310., 103.),
        Some(Action::Select(Panel::Monitor))
    );
    assert_eq!(t.hit(Panel::Monitor, 420., 21.), Some(Action::Settings));
    assert_eq!(t.hit(Panel::Monitor, 370., 21.), None);
}

#[test]
fn disabled_ai_still_has_a_visible_settings_target_and_no_history_hit() {
    let mut t = crate::tools::Tools::default();
    for enabled in [true, false] {
        for service in &mut t.usage.services {
            service.enabled = enabled;
        }
        let items = t.usage.overview_items().collect::<Vec<_>>();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].action(), Action::Settings);
        assert_eq!(t.usage.describe(items[0], false), crate::i18n::tr("设置"));
        assert_eq!(t.hit(Panel::Usage, CX, 186.), Some(Action::Settings));
        assert_eq!(t.hit(Panel::Usage, CX, 90.), None);
    }
    assert_eq!(t.hit(Panel::Detail(2), CX, 170.), None);
}

#[test]
fn usage_keyboard_targets_match_the_sorted_tiles_and_setup_card() {
    let mut t = crate::tools::Tools::default();
    t.usage.hide_empty = true;
    t.usage.order = [2, 1, 4, 3];
    t.usage.services[1].auto = true;
    t.usage.services[2].enabled = false;
    t.usage.records[0] = Some(crate::usage::Record::manual(32.));
    for list in [false, true] {
        t.usage.list = list;
        let items = t.usage.overview_items().collect::<Vec<_>>();
        assert_eq!(items.len(), 3);
        for (slot, item) in items.into_iter().enumerate() {
            let (x, y, w, h) = t.usage.rect(slot, item);
            let (action, name) = match slot {
                0 => (Action::Select(Panel::Detail(1)), "ChatGPT"),
                1 => (Action::Select(Panel::Detail(0)), "Claude"),
                _ => (Action::Settings, crate::i18n::tr("＋ 接入更多服务")),
            };
            assert_eq!(item.action(), action);
            assert_eq!(t.hit(Panel::Usage, x + w / 2., y + h / 2.), Some(action));
            let spoken = t.usage.describe(item, true);
            assert!(spoken.contains(name));
            if slot == 1 {
                assert!(spoken.contains("68%"));
            }
        }
    }
    t.usage.hide_empty = false;
    assert_eq!(
        t.usage.overview_items().last().unwrap().action(),
        Action::Select(Panel::Detail(3))
    );
}
#[test]
fn usage_tabs_details_and_preemption() {
    let mut t = crate::tools::Tools::default();
    assert_eq!(t.hit(Panel::Usage, CX, 186.), Some(Action::Settings));
    t.usage.records[0] = Some(crate::usage::Record::manual(68.));
    t.usage.hide_empty = true;
    assert_eq!(t.hit(Panel::Usage, 392., 21.), None);
    assert_eq!(t.hit(Panel::Usage, 419., 21.), Some(Action::Settings));
    assert_eq!(t.hit(Panel::Usage, 305., 70.), Some(Action::Settings));
    t.usage.hide_empty = false;
    assert_eq!(t.hit(Panel::Files, 285., 20.), Some(Action::More));
    t.hub.toggle_more(Panel::Files);
    assert_eq!(
        t.hit(Panel::Files, 300., 126.),
        Some(Action::Select(Panel::Usage))
    );
    t.hub.more_cursor = None;
    assert_eq!(t.hit(Panel::Usage, 369., 20.), None);
    assert_eq!(
        t.hit(Panel::Usage, 200., 65.),
        Some(Action::Select(Panel::Detail(0)))
    );
    t.usage.services[0].enabled = false;
    assert_eq!(
        t.hit(Panel::Usage, 200., 65.),
        Some(Action::Select(Panel::Detail(1)))
    );
    t.usage.list = true;
    assert_eq!(
        t.hit(Panel::Usage, 120., 155.),
        Some(Action::Select(Panel::Detail(3)))
    );
    assert_eq!(
        t.hit(Panel::Detail(3), 91., 22.),
        Some(Action::Select(Panel::Usage))
    );
    let mut ui = Ui {
        allowed: true,
        ai_summary: true,
        ..Ui::default()
    };
    ui.prefs.inline = true;
    ui.prefs.idle_monitor = true;
    assert_eq!(ui.update(0., false).0, Mode::AiSummary);
    assert!(ui.motion.shape.h > 0.);
    ui.ai_alert = Some((2, 5.));
    assert_eq!(ui.update(1., false).0, Mode::AiAlert(2));
    ui.notice = Some(Notice::demo());
    assert_eq!(ui.update(2., false).0, Mode::Notice);
    ui.notice = None;
    assert_eq!(ui.update(6., false).0, Mode::AiSummary);
    ui.clock_hover(true, 0., 7., false);
    assert_eq!(ui.update(7., false).0, Mode::Panel(Panel::Usage));
    assert!(ui.motion.shape.h * MAX_SCALE <= HEIGHT as f64);
    assert!(ui.motion.shape.half_width(0.) * 1.2 <= CX);
    ui.allowed = false;
    assert_eq!(ui.update(8., false).0, Mode::Hidden);
}
fn level(serial: u32) -> Indicator {
    Indicator::new(serial, "volume", 61, String::new()).unwrap()
}

#[test]
fn burst_of_volume_keys_replaces_the_previous_indicator() {
    let mut ui = active();
    assert!(ui.show_indicator(level(12)));
    assert_eq!(ui.update(1., false), (Mode::Indicator, false));
    assert!(ui.show_indicator(level(13)));
    assert!(!ui.clear_indicator(12));
    assert_eq!(ui.update(2., false).0, Mode::Indicator);
    assert!(ui.clear_indicator(13));
    assert_eq!(ui.update(3., false).0, Mode::Compact);
}

#[test]
fn indicator_priority_and_idle_restore() {
    let mut ui = Ui::default();
    assert!(!ui.show_indicator(level(1)));
    ui.allowed = true;
    assert!(ui.show_indicator(level(2)));
    assert_eq!(ui.update(1., false).0, Mode::Indicator);
    ui.notice = Some(Notice::demo());
    assert_eq!(ui.update(1.1, false).0, Mode::Notice);
    assert!(ui.indicator.is_none());
    assert!(!ui.show_indicator(level(3)));
    ui.notice = None;
    assert_eq!(ui.update(3., false), (Mode::Hidden, false));
    ui.drag = Some(0.3);
    assert!(!ui.show_indicator(level(4)));
}

#[test]
fn levels_are_bounded_and_durations_do_not_require_polling() {
    assert!(Indicator::new(1, "unknown", 0, String::new()).is_none());
    for (kind, input, expected, ttl) in [
        ("brightness", 112, 100, 1500),
        ("volume", 124, 124, 1500),
        ("muted", 56, 0, 1500),
        ("battery", -2, 0, 2400),
        ("charging", 67, 67, 2400),
        ("output", 67, -1, 2400),
    ] {
        let event = Indicator::new(1, kind, input, String::new()).unwrap();
        assert_eq!((event.percent, event.duration()), (expected, ttl));
    }
}

#[test]
fn middle_click_only_controls_available_music() {
    let mut ui = active();
    for mode in [Mode::Compact, Mode::Expanded] {
        assert!(ui.middle_click(mode, 1.).is_some());
    }
    for mode in [Mode::Hidden, Mode::Indicator, Mode::Notice] {
        assert!(ui.middle_click(mode, 1.).is_none());
    }
    ui.show_indicator(level(1));
    assert!(ui.middle_click(Mode::Compact, 1.).is_none());
    ui.clear_indicator(1);
    ui.players.update(
        Track {
            can_pause: false,
            ..Track::demo()
        },
        2.,
    );
    assert!(ui.middle_click(Mode::Expanded, 2.).is_none());
}

#[test]
fn chat_badge_does_not_block_media_notifications_or_osd() {
    let mut ui = Ui {
        allowed: true,
        chat_badge: Some(crate::chat::Client::Wechat),
        ..Default::default()
    };
    assert_eq!(ui.update(1., false), (Mode::ChatBadge, false));
    assert_eq!(
        hit(Mode::ChatBadge, None, u32::MAX, CX, 20.),
        Some(Hit::Open(u32::MAX))
    );
    assert!(hit(Mode::ChatBadge, None, 0, CX + 100., 20.).is_none());
    assert!(ui.middle_click(Mode::ChatBadge, 1.).is_none());
    ui.players.update(Track::demo(), 2.);
    assert_eq!(ui.update(2., false).0, Mode::Compact);
    ui.show_indicator(level(1));
    assert_eq!(ui.update(3., false).0, Mode::Indicator);
    ui.notice = Some(Notice::demo());
    assert_eq!(ui.update(4., false).0, Mode::Notice);
    ui.allowed = false;
    assert_eq!(ui.update(5., false).0, Mode::Hidden);
}

fn active() -> Ui {
    let mut ui = Ui {
        allowed: true,
        ..Default::default()
    };
    ui.players.update(Track::demo(), 0.);
    ui
}

#[test]
fn idle_has_no_frame_source_and_empty_pointer_area() {
    let mut ui = Ui {
        allowed: true,
        ..Default::default()
    };
    assert_eq!(ui.update(10., true), (Mode::Hidden, false));
    assert!(!ui.motion.shape.contains(CX, 0.));
}

#[test]
fn demo_uses_the_managed_surface_and_preserves_real_media() {
    let mut ui = Ui::default();
    ui.preview(true, 0.);
    // No permission to show the main window until GNOME positions it.
    assert_eq!(ui.update(0.1, false).0, Mode::Hidden);
    ui.allowed = true;
    assert_eq!(ui.update(0.2, false).0, Mode::Compact);
    let mut real = Track::demo();
    real.owner = ":1.245".into();
    ui.players.update(real, 1.);
    assert_eq!(ui.track(1.).unwrap().owner, "demo");
    ui.notice = Some(Notice {
        serial: 19,
        ..Default::default()
    });
    assert_eq!(ui.update(1.1, false).0, Mode::Notice);
    ui.preview(false, 1.2);
    assert_eq!(ui.notice.take().unwrap().serial, 19);
    assert_eq!(ui.track(1.2).unwrap().owner, ":1.245");
    assert_eq!(ui.update(1.3, false).0, Mode::Compact);
}

#[test]
fn ending_demo_clears_sample_notification_and_pointer_capture() {
    let mut ui = Ui {
        allowed: true,
        ..Default::default()
    };
    ui.preview(true, 5.);
    ui.notice = Some(Notice::demo());
    ui.drag = Some(0.2);
    ui.preview(false, 6.);
    assert!(ui.drag.is_none());
    assert!(ui.notice.is_none());
    assert_eq!(ui.update(6., true), (Mode::Hidden, false));
}

#[test]
fn pause_grace_is_only_for_real_playback_and_does_not_restart() {
    let mut players = Players::default();
    let mut t = Track::demo();
    t.paused = true;
    t.playing = false;
    players.update(t.clone(), 0.);
    assert!(players.current(0.).is_none());
    players.update(Track::demo(), 1.);
    players.update(t.clone(), 2.);
    players.update(t, 6.);
    assert!(players.current(6.999).is_some());
    assert!(players.current(7.).is_none());
}

#[test]
fn latest_playback_wins_over_metadata_changes_and_pauses() {
    let mut p = Players::default();
    let mut b = Track::demo();
    b.owner = "other".into();
    p.update(Track::demo(), 0.);
    p.update(b.clone(), 1.);
    p.update(Track::demo(), 2.);
    assert_eq!(p.current(2.).unwrap().owner, "other");
    b.paused = true;
    b.playing = false;
    p.update(b, 3.);
    assert_eq!(p.current(3.).unwrap().owner, "demo");
    p.remove("demo");
    assert_eq!(p.current(3.).unwrap().owner, "other");
    p.remove("other");
    assert!(p.current(3.).is_none());
}

#[test]
fn hover_delay_drag_and_reduced_motion() {
    let mut ui = active();
    assert_eq!(ui.update(0., false), (Mode::Compact, false));
    ui.pointer(true, 0.);
    assert_eq!(ui.update(0.149, false), (Mode::Compact, true));
    assert_eq!(ui.update(0.151, false).0, Mode::Expanded);
    assert_eq!(ui.motion.shape.h, 166.);
    ui.drag = Some(0.8);
    ui.pointer(false, 0.16);
    assert_eq!(ui.update(0.57, false).0, Mode::Expanded);
    ui.drag = None;
    assert_eq!(ui.update(0.58, false).0, Mode::Compact);
    ui.pointer(true, 1.);
    ui.update(1.2, false);
    ui.pointer(false, 1.3);
    assert_eq!(ui.update(1.69, false).0, Mode::Expanded);
    assert_eq!(ui.update(1.71, false).0, Mode::Compact);
}

#[test]
fn notification_interruption_and_shell_suppression() {
    let mut ui = active();
    ui.pointer(true, 0.);
    assert_eq!(ui.update(0.3, false).0, Mode::Expanded);
    ui.notice = Some(Notice::demo());
    assert_eq!(ui.update(0.4, false), (Mode::Notice, false));
    assert_eq!(hit(Mode::Notice, None, 17, CX, 20.), Some(Hit::Open(17)));
    ui.allowed = false;
    assert_eq!(ui.update(0.5, true), (Mode::Hidden, false));
    ui.notice = None;
    ui.allowed = true;
    assert_eq!(ui.update(0.6, false).0, Mode::Compact);
    ui.players.remove("demo");
    assert_eq!(ui.update(0.8, false).0, Mode::Hidden);
}

#[test]
fn shape_and_controls_are_consistent() {
    let shape = Shape::for_mode(Mode::Compact);
    assert!(!shape.contains(CX + 109., 39.));
    assert!(shape.contains(CX + 115., 1.));
    assert!(!shape.contains(CX, 45.));
    let mut t = Track::demo();
    for (x, h) in [
        (CX - 64., Hit::Previous),
        (CX, Hit::Toggle),
        (CX + 64., Hit::Next),
    ] {
        assert_eq!(hit(Mode::Expanded, Some(&t), 0, x, BUTTON_Y), Some(h));
    }
    assert_eq!(
        hit(Mode::Expanded, Some(&t), 0, SEEK_X + SEEK_W / 2., SEEK_Y),
        Some(Hit::Seek(0.5))
    );
    assert_eq!((fraction(-30.), fraction(490.)), (0., 1.));
    t.can_next = false;
    t.id.clear();
    assert!(hit(Mode::Expanded, Some(&t), 0, CX + 64., BUTTON_Y).is_none());
    assert!(hit(Mode::Expanded, Some(&t), 0, CX, SEEK_Y).is_none());
    assert!(hit(Mode::Compact, Some(&t), 0, CX, BUTTON_Y).is_none());
}

#[test]
fn spring_reverses_continuously_and_stays_inside_surface() {
    let mut m = Motion::default();
    m.advance(Mode::Compact, 0., false);
    for frame in 1..=90 {
        let target = if (8..=11).contains(&frame) {
            Mode::Compact
        } else {
            Mode::Expanded
        };
        let before = m.shape.h;
        let active = m.advance(target, frame as f64 / 60., true);
        assert!((before - m.shape.h).abs() < 24.);
        assert!(m.shape.h < HEIGHT as f64 && m.shape.h > 0.);
        assert!(m.shape.half_width(0.) < CX);
        if frame == 90 {
            assert!(!active);
            assert_eq!(m.shape.h, 166.);
        }
    }
}

#[test]
fn progress_clamps_to_duration_and_stops_on_pause() {
    let mut t = Track::demo();
    t.rate = 1.5;
    assert_eq!(t.elapsed(10.), 107.);
    assert_eq!(t.elapsed(600.), 246.);
    t.playing = false;
    assert_eq!(t.elapsed(10.), 92.);
    t.length = 0.;
    assert!(!t.seekable());
}

#[test]
fn scaled_cairo_output_matches_clickable_cards_and_gaps() {
    use crate::{draw::View, native::*, tools::Tools};
    unsafe extern "C" {
        fn cairo_surface_flush(surface: Ptr);
        fn cairo_image_surface_get_data(surface: Ptr) -> *const u32;
    }
    let mut tools = Tools::default();
    tools.hub.focus.started = true;
    let mut ui = Ui {
        allowed: true,
        panel: Some(Panel::Usage),
        ..Ui::default()
    };
    for (scale, available) in [
        (1.25, Surface::MAX),
        (MAX_SCALE, Surface::MAX),
        (
            MAX_SCALE,
            Surface {
                width: 501,
                height: 213,
            },
        ),
    ] {
        ui.prefs.scale = scale;
        ui.prefs.available = available;
        let mode = ui.update_view(1., false, Some(&tools.hub)).0;
        let shape = ui.motion.shape;
        let surface = ui.prefs.surface();
        let projection = surface.project(shape);
        let view = View {
            mode,
            shape,
            tools: &tools,
            opacity: 1.,
            time: 1.,
            animate: false,
            glow: 0.6,
            pulse: None,
            track: None,
            cover: None,
            notice: None,
            chat_badge: None,
            indicator: None,
            icon: None,
            drag: None,
            volume_drag: None,
            hot: None,
        };
        unsafe {
            let bitmap = cairo_image_surface_create(0, surface.width, surface.height);
            let cr = cairo_create(bitmap);
            view.draw_projected(cr, projection);
            cairo_surface_flush(bitmap);
            let pixels = cairo_image_surface_get_data(bitmap);
            for (x, y, opaque) in [
                (3., 100., true),
                (398., 100., false),
                (509., 100., true),
                (256., 231., true),
                (256., 3., false),
            ] {
                let px = projection.x(x).floor() as i32;
                let py = (y * projection.scale).floor() as i32;
                assert!((0..surface.width).contains(&px) && (0..surface.height).contains(&py));
                let pixel = *pixels.add((py * surface.width + px) as usize);
                let alpha = pixel >> 24;
                assert_eq!(alpha, if opaque { 255 } else { 0 });
                // The focus card has its own lavender surface. It must not
                // tint the dark main card or fill the transparent gutter.
                if opaque && x > 404. {
                    assert!([0, 8, 16].iter().all(|shift| (pixel >> shift) & 255 > 138));
                    assert!((pixel & 255) > ((pixel >> 8) & 255));
                } else if opaque {
                    assert!([0, 8, 16].iter().all(|shift| (pixel >> shift) & 255 < 100));
                }
                let (x, y) = projection.coords(px as f64 + 0.5, py as f64 + 0.5);
                assert_eq!(shape.contains(x, y), opaque);
            }
            cairo_destroy(cr);
            cairo_surface_destroy(bitmap);
        }
        for closing in [false, true] {
            let mut moving = shape;
            if closing {
                moving.layout = Layout::Standard;
                moving.w = 436.;
                moving.h = 225.;
            } else {
                moving.w *= 0.87;
                moving.h *= 0.86;
            }
            moving.fluid = true;
            for split in [0.2, 0.52, 0.85] {
                moving.split = split;
                let projection = surface.project(moving);
                let mid = CX + moving.w * moving.seam.0;
                let frame = View {
                    shape: moving,
                    animate: true,
                    ..view
                };
                unsafe {
                    let bitmap = cairo_image_surface_create(0, surface.width, surface.height);
                    let cr = cairo_create(bitmap);
                    frame.draw_projected(cr, projection);
                    cairo_surface_flush(bitmap);
                    let pixels = cairo_image_surface_get_data(bitmap);
                    for py in (1..(moving.h * projection.scale) as i32 - 1).step_by(3) {
                        let center = projection.x(mid).floor() as i32;
                        // Integrate across the pixel, including slits narrower
                        // than a pixel which a centre or corner test misses.
                        let mut coverage = [0.; 49];
                        for row in 0..8 {
                            let y = (py as f64 + (row as f64 + 0.5) / 8.) / projection.scale;
                            for (l, r) in moving.spans(y).into_iter().flatten() {
                                let (left, right) = (projection.x(l), projection.x(r));
                                for (i, area) in coverage.iter_mut().enumerate() {
                                    let x = (center - 24) as f64 + i as f64;
                                    *area += (right.min(x + 1.) - left.max(x)).max(0.) / 8.;
                                }
                            }
                        }
                        for px in center - 24..=center + 24 {
                            let (x, y) = projection.coords(px as f64 + 0.5, py as f64 + 0.5);
                            let area = coverage[(px - center + 24) as usize];
                            let alpha = *pixels.add((py * surface.width + px) as usize) >> 24;
                            assert!(
                                (alpha as f64 - 255. * area).abs() <= 30.,
                                "{closing} {split} ({x}, {y}) area={area}, alpha={alpha}"
                            );
                        }
                    }
                    cairo_destroy(cr);
                    cairo_surface_destroy(bitmap);
                }
            }
        }
    }
}

#[test]
fn actual_png_output_decodes_and_has_transparent_corners() {
    use crate::{art, draw, native::*};
    let dir = std::env::temp_dir().join(format!("island-render-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    draw::render(&dir, 0.6).unwrap();
    for name in [
        "compact",
        "expanded",
        "notification",
        "expanded-no-art",
        "vinyl-player",
        "vinyl-focus",
        "vinyl-notice",
    ] {
        let path = dir.join(format!("{name}.png"));
        let bytes = art::bytes(&format!("file://{}", path.display()), false).unwrap();
        let a = art::Art::decode(&bytes).unwrap();
        unsafe {
            let p = gdk_pixbuf_read_pixels(a.pixbuf);
            let w = gdk_pixbuf_get_width(a.pixbuf);
            assert_eq!(gdk_pixbuf_get_n_channels(a.pixbuf), 4);
            assert_eq!(*p.add(3), 0);
            assert_eq!(*p.add(w as usize / 2 * 4 + 3), 255);
        }
    }
    // Sample actual paint on both sides of the same pass-through gaps the
    // Wayland input region uses. PNGs include a ten-pixel bottom margin.
    for (name, left, gap, right, y) in [
        ("duet-player", 170., 327., 405., 85.),
        ("duet-focus", 255., 398., 460., 90.),
        ("duet-compact", 200., 297., 345., 29.),
        ("duet-notice", 144., 346., 400., 37.),
    ] {
        let bytes = std::fs::read(dir.join(format!("{name}.png"))).unwrap();
        let a = art::Art::album(&bytes).unwrap();
        unsafe {
            let stride = gdk_pixbuf_get_rowstride(a.pixbuf) as usize;
            let scale = gdk_pixbuf_get_width(a.pixbuf) as f64 / WIDTH as f64;
            let pixels = gdk_pixbuf_read_pixels(a.pixbuf);
            assert_eq!(gdk_pixbuf_get_n_channels(a.pixbuf), 4);
            let alpha =
                |x: f64| *pixels.add((y * scale) as usize * stride + (x * scale) as usize * 4 + 3);
            assert_eq!(
                [alpha(left), alpha(gap), alpha(right)],
                [255, 0, 255],
                "{name}"
            );
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}
