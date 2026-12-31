use super::*;
use crate::{
    hub::{Hub, Theme},
    model::{Notice, Pair, Ui},
    tools::Panel,
};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} != {b}");
}

fn sample(hz: usize, speed: f64, profile: MotionProfile) -> Motion {
    let mut motion = Motion {
        profile,
        speed,
        ..Motion::default()
    };
    motion.advance(Mode::Compact, 0., false);
    for frame in 1..=hz / 6 {
        motion.advance(Mode::Expanded, frame as f64 / hz as f64, true);
    }
    motion
}

#[test]
fn equal_elapsed_time_matches_across_frame_rates_and_skipped_frames() {
    for profile in [
        MotionProfile::Balanced,
        MotionProfile::Soft,
        MotionProfile::Snappy,
    ] {
        for speed in [0.5, 1., 2.] {
            let reference = sample(120, speed, profile);
            for hz in [6, 24, 30, 60, 90, 144, 240] {
                let m = sample(hz, speed, profile);
                close(m.shape.h, reference.shape.h);
                close(m.shape.w, reference.shape.w);
                close(m.shape.detail, reference.shape.detail);
                for (v, expected) in m.velocity.into_iter().zip(reference.velocity) {
                    close(v, expected);
                }
            }
        }
    }
}

#[test]
fn profiles_change_response_but_reach_the_same_goal() {
    let mut heights = Vec::new();
    for name in ["soft", "balanced", "snappy"] {
        let mut m = Motion {
            profile: MotionProfile::parse(name),
            ..Motion::default()
        };
        m.advance(Mode::Hidden, 0., false);
        m.advance(Mode::Expanded, 0.08, true);
        heights.push(m.shape.h);
        assert!(!m.advance(Mode::Expanded, 2., true));
        assert_eq!(m.shape.h, 166.);
        assert_eq!(m.velocity, [0.; 7]);
    }
    assert!(heights[0] < heights[1] && heights[1] < heights[2]);
    assert_eq!(MotionProfile::parse("unknown"), MotionProfile::Balanced);
    close(
        sample(60, 0.1, MotionProfile::Soft).shape.h,
        sample(60, 0.5, MotionProfile::Soft).shape.h,
    );
    close(
        sample(60, 20., MotionProfile::Soft).shape.h,
        sample(60, 2., MotionProfile::Soft).shape.h,
    );
}

#[test]
fn reversing_keeps_momentum_and_long_idle_is_not_transition_time() {
    let mut m = Motion::default();
    m.advance(Mode::Compact, 1., false);
    m.wake(600.);
    m.advance(Mode::Expanded, 600.04, true);
    let (height, velocity) = (m.shape.h, m.velocity[1]);
    assert!(height > 40. && height < 100. && velocity > 0.);
    m.advance(Mode::Compact, 600.04, true);
    close(m.shape.h, height);
    close(m.velocity[1], velocity);
    m.advance(Mode::Compact, 600.041, true);
    assert!(m.shape.h > height && m.velocity[1] > 0.);
    m.wake(600.8);
    assert!(!m.advance(Mode::Compact, 600.8, true));
    assert_eq!(m.shape.h, 40.);
    assert_eq!(m.velocity, [0.; 7]);
}

#[test]
fn process_start_and_wakeup_use_the_first_frame_interval_not_uptime() {
    let mut m = Motion::default();
    let startup = 123_456.;
    assert!(m.advance(Mode::Expanded, startup, true));
    assert_eq!(m.shape.h, 0.);
    assert!(m.advance(Mode::Expanded, startup + 1. / 60., true));
    let initial = m.shape.h;
    assert!((0. ..20.).contains(&initial));
    m.advance(Mode::Hidden, startup + 1., false);
    m.wake(startup + 600.);
    assert!(m.advance(Mode::Expanded, startup + 600. + 1. / 60., true));
    close(m.shape.h, initial);
}

#[test]
fn notification_cancels_clock_effect_and_meets_the_paint_deadline() {
    let mut ui = Ui {
        allowed: true,
        ..Ui::default()
    };
    ui.motion.profile = MotionProfile::Soft;
    ui.motion.speed = 0.5;
    ui.clock_hover(true, 7., 2., true);
    ui.notice = Some(Notice::demo());
    assert_eq!(ui.update(2.1, true).0, Mode::Notice);
    assert!(ui.motion.shape.h >= 20. && ui.motion.shape.note >= 0.25);
    assert!(ui.clock.pulse.is_none());
}

#[test]
fn slowest_notifications_become_paintable_in_all_layouts_and_profiles() {
    use crate::model::Side;
    for profile in [
        MotionProfile::Balanced,
        MotionProfile::Soft,
        MotionProfile::Snappy,
    ] {
        for layout in [
            Layout::Standard,
            Layout::Vinyl,
            Layout::Pair(Pair::Notice(Side::Focus)),
            Layout::Pair(Pair::Notice(Side::Music)),
            Layout::Pair(Pair::Triple),
        ] {
            let target = Shape::presented(Mode::Notice, layout);
            for (animate, lite) in [(true, false), (true, true), (false, false)] {
                for fluid in [false, true] {
                    let mut m = Motion {
                        speed: 0.5,
                        profile,
                        fluid,
                        ..Motion::default()
                    };
                    m.wake(30.);
                    // Leave generous time for Shell's 450 ms paint handshake,
                    // even if GTK only produces one frame every 100 ms.
                    m.step(target, 30.1, animate, Effect::None, lite);
                    assert!(
                        m.shape.h >= 20. && m.shape.note >= 0.25,
                        "{profile:?}, {layout:?}"
                    );
                    // Interrupt an in-flight close with another notification.
                    m.advance(Mode::Hidden, 30.16, animate);
                    m.step(target, 30.26, animate, Effect::None, lite);
                    assert!(m.shape.h >= 20. && m.shape.note >= 0.25);
                }
            }
        }
    }
}

#[test]
fn pulse_clock_tracks_speed_changes_and_cancels_on_reduced_motion() {
    let mut ui = Ui {
        allowed: true,
        ..Ui::default()
    };
    let mut hub = Hub::default();
    ui.motion.speed = 0.5;
    ui.clock_hover(true, 0., 10., true);
    ui.update_view(10.4, true, Some(&hub));
    close(10.4 - ui.clock.pulse.unwrap().start, 0.2);
    ui.motion.speed = 2.;
    ui.update_view(10.6, true, Some(&hub));
    close(10.6 - ui.clock.pulse.unwrap().start, 0.6);
    ui.update_view(10.8, true, Some(&hub));
    assert!(ui.clock.pulse.is_none());
    ui.clock_hover(false, 0., 11., false);
    ui.update_view(11.6, false, Some(&hub));
    ui.clock_hover(true, 0., 12., true);
    assert!(ui.clock.pulse.is_some());
    hub.style.lite = true;
    ui.update_view(12.01, true, Some(&hub));
    assert!(ui.clock.pulse.is_none());
}

#[test]
fn reduced_motion_is_monotone_and_disabling_animation_is_immediate() {
    let mut motion = Motion::default();
    let pair = Shape::presented(Mode::Expanded, Layout::Pair(Pair::Player));
    motion.advance(Mode::Hidden, 0., false);
    motion.step(pair, 0.04, true, Effect::Jelly, false);
    let mut last = motion.shape.h;
    for i in 1..=30 {
        motion.step(pair, 0.04 + i as f64 / 60., true, Effect::None, true);
        assert!((last..=pair.h).contains(&motion.shape.h));
        assert_eq!(motion.shape.split, 1.);
        assert!(!motion.shape.fluid);
        last = motion.shape.h;
    }
    assert_eq!(last, pair.h);
    assert!(!motion.advance(Mode::Hidden, 0.55, false));
    assert_eq!(motion.shape.h, 0.);
    assert_eq!(motion.shape.split, 0.);
    assert_eq!(motion.velocity, [0.; 7]);
}

#[test]
fn split_is_bounded_and_does_not_reopen_after_merging_or_changing_theme() {
    let mut ui = Ui {
        allowed: true,
        panel: Some(Panel::Files),
        ..Ui::default()
    };
    let mut hub = Hub::default();
    ui.update_view(0., false, Some(&hub));
    hub.focus.started = true;
    let mut last = 0.;
    for i in 1..=80 {
        ui.update_view(i as f64 / 60., true, Some(&hub));
        let split = ui.motion.shape.split;
        assert!((last..=1.).contains(&split));
        last = split;
    }
    assert_eq!(last, 1.);
    hub.focus.started = false;
    for i in 81..=160 {
        ui.update_view(i as f64 / 60., true, Some(&hub));
        let split = ui.motion.shape.split;
        assert!((0. ..=last).contains(&split));
        last = split;
    }
    assert_eq!(last, 0.);
    assert_eq!(ui.motion.shape.seam, (0., 0.));
    hub.focus.started = true;
    ui.update_view(3., false, Some(&hub));
    assert_eq!(ui.motion.shape.split, 1.);
    hub.style.theme = Theme::Glass;
    ui.update_view(3.01, true, Some(&hub));
    assert_eq!(ui.motion.shape.split, 0.);
    assert_eq!(ui.motion.shape.seam, (0., 0.));
    assert!(!ui.motion.shape.fluid);
}
