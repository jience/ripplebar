use super::*;
use crate::{
    model::{Effect, HEIGHT, Notice, Ui},
    tools::Tools,
};

fn player() -> Ui {
    let mut ui = Ui {
        allowed: true,
        ..Ui::default()
    };
    ui.preview(true, 0.);
    ui.prefs.inline = true;
    ui
}
fn set(ui: &mut Ui, t: &Tools, now: f64) -> Mode {
    ui.update_view(now, false, Some(&t.hub)).0
}
fn click(ui: &Ui, t: &Tools, m: Mode, x: f64, y: f64) -> Option<Hit> {
    ui.surface_hit(t, m, 1., x, y)
}

#[test]
fn quiet_clock_expands_and_returns_to_native_clock() {
    let mut ui = player();
    let t = Tools::default();
    assert_eq!(set(&mut ui, &t, 0.), Mode::Compact);
    assert_eq!(ui.motion.shape.h, 0.);
    ui.clock_hover(true, 0., 1., true);
    assert_eq!(set(&mut ui, &t, 1.), Mode::Expanded);
    assert_eq!(ui.motion.shape.layout, Layout::Panorama);
    assert_eq!(ui.motion.shape.w, 438.);
    ui.clock_hover(false, 0., 2., false);
    set(&mut ui, &t, 2.5);
    assert_eq!(ui.motion.shape.h, 0.);
    ui.prefs.inline = false;
    assert_eq!(set(&mut ui, &t, 3.), Mode::Compact);
    assert_eq!(ui.motion.shape.h, 40.);
}

#[test]
fn active_focus_and_music_have_distinct_click_targets() {
    let mut ui = player();
    let mut t = Tools::default();
    t.hub.focus.action(0, 200);
    let mini = set(&mut ui, &t, 1.);
    assert_eq!(ui.motion.shape.layout, Layout::Pair(Pair::Mini));
    assert_eq!(
        click(&ui, &t, mini, 175., 31.),
        Some(Hit::Companion(Side::Music))
    );
    assert_eq!(
        click(&ui, &t, mini, 360., 31.),
        Some(Hit::Companion(Side::Focus))
    );
    assert_eq!(click(&ui, &t, mini, 297., 31.), None);
    ui.clock_hover(true, 0., 1., false);
    let view = set(&mut ui, &t, 1.);
    assert_eq!(ui.motion.shape.layout, Layout::Pair(Pair::Player));
    assert_eq!(click(&ui, &t, view, 327., 70.), None);
    assert_eq!(
        click(&ui, &t, view, 397., 84.),
        Some(Hit::Companion(Side::Focus))
    );
    ui.panel = Some(Panel::Focus);
    let timer = set(&mut ui, &t, 1.1);
    assert_eq!(
        click(&ui, &t, timer, 458., 70.),
        Some(Hit::Companion(Side::Music))
    );
    for (x, a) in [
        (426., Hit::Previous),
        (458., Hit::Toggle),
        (490., Hit::Next),
    ] {
        assert_eq!(click(&ui, &t, timer, x, 206.), Some(a));
    }
    assert_eq!(
        click(&ui, &t, timer, 58., 202.),
        Some(Hit::Tool(Action::Button(0)))
    );
    t.hub.focus.action(2, 202);
    ui.panel = None;
    set(&mut ui, &t, 1.4);
    assert_eq!(ui.motion.shape.layout, Layout::Standard);
}
#[test]
fn split_files_preserve_shelf_buttons_and_block_drag_through_gap() {
    let mut t = Tools::default();
    let mut ui = player();
    t.shelf.paths.push("preview.png".into());
    ui.panel = Some(Panel::Files);
    let m = set(&mut ui, &t, 1.);
    assert_eq!(
        click(&ui, &t, m, 44., 100.),
        Some(Hit::Tool(Action::Tile(0)))
    );
    assert_eq!(
        click(&ui, &t, m, 312., 28.),
        Some(Hit::Tool(Action::Settings))
    );
    assert_eq!(ui.motion.shape.panel_coords(44., 100.), Some((104., 92.)));
    assert!(ui.motion.shape.panel_coords(400., 100.).is_none());
    assert!(ui.motion.shape.panel_coords(460., 100.).is_none());
    assert_eq!(click(&ui, &t, m, 400., 100.), None);
    assert_eq!(
        click(&ui, &t, m, 459., 100.),
        Some(Hit::Companion(Side::Music))
    );
}
#[test]
fn notification_never_owns_other_cards_and_restores_panel() {
    let mut t = Tools::default();
    let mut ui = player();
    ui.panel = Some(Panel::Files);
    ui.notice = Some(Notice {
        serial: 56,
        ..Notice::demo()
    });
    let m = set(&mut ui, &t, 1.);
    assert_eq!(click(&ui, &t, m, 100., 52.), Some(Hit::Open(56)));
    assert_eq!(
        click(&ui, &t, m, 375., 52.),
        Some(Hit::Companion(Side::Music))
    );
    t.hub.focus.started = true;
    let m = set(&mut ui, &t, 2.);
    assert_eq!(ui.motion.shape.layout, Layout::Pair(Pair::Triple));
    assert_eq!(
        click(&ui, &t, m, 165., 30.),
        Some(Hit::Companion(Side::Music))
    );
    assert_eq!(
        click(&ui, &t, m, 356., 30.),
        Some(Hit::Companion(Side::Focus))
    );
    assert_eq!(click(&ui, &t, m, CX, 55.), None);
    assert_eq!(click(&ui, &t, m, CX, 89.), Some(Hit::Open(56)));
    ui.notice = None;
    assert_eq!(set(&mut ui, &t, 2.1), Mode::Panel(Panel::Files));
    ui.allowed = false;
    assert_eq!(set(&mut ui, &t, 2.2), Mode::Hidden);
    assert!(!ui.motion.shape.contains(CX, 20.));
}
#[test]
fn all_music_layouts_share_capability_checks_and_seek_coordinates() {
    let mut ui = player();
    let mut t = Tools::default();
    ui.clock_hover(true, 0., 1., false);
    for (theme, timer, layout) in [
        (Theme::Adaptive, false, Layout::Panorama),
        (Theme::Adaptive, true, Layout::Pair(Pair::Player)),
        (Theme::Vinyl, true, Layout::Vinyl),
    ] {
        t.hub.style.theme = theme;
        t.hub.focus.started = timer;
        ui.demo = Some(Track::demo());
        let mode = set(&mut ui, &t, 1.);
        assert_eq!(ui.motion.shape.layout, layout);
        let ctl = PlayerControls::new(layout).unwrap();
        for (x, a) in [
            (ctl.center, Hit::Toggle),
            (ctl.center - ctl.gap, Hit::Previous),
            (ctl.center + ctl.gap, Hit::Next),
        ] {
            assert_eq!(click(&ui, &t, mode, x, ctl.y), Some(a));
        }
        let x = ctl.seek_x + ctl.seek_w * 0.5;
        assert_eq!(click(&ui, &t, mode, x, ctl.seek_y), Some(Hit::Seek(0.5)));
        assert_eq!(ui.motion.shape.fraction(ctl.seek_x - 55.), 0.);
        assert_eq!(ui.motion.shape.fraction(ctl.seek_x + ctl.seek_w + 2.), 1.);
        let track = ui.demo.as_mut().unwrap();
        track.can_pause = false;
        track.can_seek = false;
        track.can_next = false;
        assert_eq!(click(&ui, &t, mode, x, ctl.seek_y), None);
        assert_eq!(click(&ui, &t, mode, ctl.center, ctl.y), None);
        assert_eq!(click(&ui, &t, mode, ctl.center + ctl.gap, ctl.y), None);
    }
}
#[test]
fn real_geometry_keeps_card_gaps_transparent_while_animating() {
    let mut ui = player();
    let mut t = Tools::default();
    t.hub.focus.started = true;
    ui.prefs.effect = Effect::Jelly;
    ui.clock_hover(true, 32., 1., true);
    ui.motion.speed = 2.;
    for frame in 0..225 {
        if frame == 55 {
            ui.panel = Some(Panel::Focus);
        }
        if frame == 110 {
            ui.notice = Some(Notice::demo());
        }
        if frame == 165 {
            ui.notice = None;
            ui.panel = None;
            t.hub.focus.started = false;
        }
        ui.update_view(1. + frame as f64 / 60., true, Some(&t.hub));
        let s = ui.motion.shape;
        assert!(s.h * 1.2 <= HEIGHT as f64);
        for y in (0..s.h as usize).step_by(4) {
            let y = y as f64 + 0.5;
            let mut previous = None;
            for (l, r) in s.spans(y).into_iter().flatten() {
                assert!(
                    (l - CX).abs() * 1.2 <= SURFACE_CX + 0.01
                        && (r - CX).abs() * 1.2 <= SURFACE_CX + 0.01
                );
                if let Some(prev) = previous {
                    assert!(!s.contains((prev + l) / 2., y));
                }
                assert!(l <= r);
                previous = Some(r);
            }
        }
    }
}
#[test]
fn sharing_single_mode_and_old_themes_do_not_reveal_secondary_activity() {
    let mut h = Hub::default();
    h.focus.started = true;
    h.sharing = true;
    assert_eq!(h.layout(Mode::Notice, true), Layout::Standard);
    h.sharing = false;
    h.style.duet = false;
    assert_eq!(h.layout(Mode::Expanded, true), Layout::Panorama);
    h.style.duet = true;
    for theme in [Theme::Black, Theme::Glass, Theme::Aura] {
        h.style.theme = theme;
        assert_eq!(h.layout(Mode::Expanded, true), Layout::Standard);
        assert_eq!(h.layout(Mode::Notice, true), Layout::Standard);
    }
    h.style.theme = Theme::Vinyl;
    assert_eq!(h.layout(Mode::Expanded, true), Layout::Vinyl);
    h.focus.adjust(1);
    assert_eq!(h.focus.seconds, 1560);
    h.focus.adjust(-100);
    assert_eq!(h.focus.seconds, 1);
}
