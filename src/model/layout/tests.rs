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
fn both_album_sizes_map_the_real_header_and_transport_controls() {
    for (theme, timer) in [
        (Theme::Adaptive, false),
        (Theme::Adaptive, true),
        (Theme::Mist, false),
        (Theme::Mist, true),
    ] {
        let mut tools = Tools::default();
        tools.hub.style.theme = theme;
        tools.hub.focus.started = timer;
        let mut ui = player();
        ui.clock_hover(true, 0., 0., false);
        for scale in [MIN_SCALE, 1.25, MAX_SCALE] {
            ui.prefs.scale = scale;
            ui.prefs.available = Surface {
                width: 550,
                height: 255,
            };
            let mode = set(&mut ui, &tools, 1.);
            let shape = ui.motion.shape;
            let pr = ui.prefs.surface().project(shape);
            let (origin, top, k) = shape.player_header().unwrap();
            assert!(ui.right_click_closes_panel(mode, origin + 248. * k, top + 22. * k));
            assert!(!ui.right_click_closes_panel(mode, origin + 248. * k, top + 96. * k));
            let target = |x, y| {
                let (x, y) = pr.coords(pr.x(x), y * pr.scale);
                click(&ui, &tools, mode, x, y)
            };
            for (tx, expected) in [
                (112., Action::Select(Panel::Dashboard)),
                (180., Action::Select(Panel::Music)),
                (248., Action::Select(Panel::Files)),
                (325., Action::More),
                (388., Action::Hold),
                (420., Action::Settings),
            ] {
                assert_eq!(
                    target(origin + tx * k, top + 22. * k),
                    Some(Hit::Tool(expected))
                );
            }
            let control = PlayerControls::new(shape.layout).unwrap();
            assert_eq!(target(control.center, control.y), Some(Hit::Toggle));
            let bar = VolumeBar::player(shape.layout).unwrap();
            assert!(
                matches!(target(bar.x+bar.width/2.,bar.y),Some(Hit::Volume(v)) if (v-0.5).abs()<1e-9)
            );
            if shape.layout == Layout::Panorama {
                assert_eq!(
                    target(130., 95.),
                    Some(Hit::Tool(Action::Select(Panel::Music)))
                );
            }
            if timer && theme == Theme::Adaptive {
                let card = Pair::Player.cards(shape.radius)[1].unwrap();
                let (x, y, _) = card.timer_control().unwrap();
                assert_eq!(target(x, y), Some(Hit::Tool(Action::ToggleFocus)));
                assert_eq!(
                    target(x, card.y + card.h * 0.4),
                    Some(Hit::Companion(Side::Focus))
                );
                assert_eq!(target(card.x - 5., y), None);
            }
        }
    }
}

#[test]
fn new_music_tab_switches_only_when_a_player_is_available() {
    let mut tools = Tools::default();
    let mut ui = player();
    ui.panel = Some(Panel::Files);
    for (theme, duet) in [
        (Theme::Adaptive, true),
        (Theme::Adaptive, false),
        (Theme::Mist, false),
    ] {
        tools.hub.style.theme = theme;
        tools.hub.style.duet = duet;
        let mode = set(&mut ui, &tools, 1.);
        let (dx, dy) = if duet { (-60., 8.) } else { (0., 0.) };
        assert_eq!(
            click(&ui, &tools, mode, 180. + dx, 22. + dy),
            Some(Hit::Tool(Action::ShowPlayer))
        );
    }
    ui.preview(false, 1.);
    let mode = set(&mut ui, &tools, 2.);
    assert_eq!(
        click(&ui, &tools, mode, 180., 22.),
        Some(Hit::Tool(Action::Select(Panel::Music)))
    );
}

#[test]
fn compact_timer_stays_in_one_island_and_respects_sharing_and_inline_mode() {
    let mut ui = player();
    let mut tools = Tools::default();
    tools.hub.focus.action(0, 100);
    tools.hub.style.duet = false;
    ui.prefs.inline = false;
    for theme in [Theme::Mist, Theme::Adaptive] {
        tools.hub.style.theme = theme;
        let mode = set(&mut ui, &tools, 1.);
        assert_eq!(mode, Mode::Compact);
        assert_eq!(ui.motion.shape.w, 276.);
        assert_eq!(
            click(&ui, &tools, mode, CX + 75., 23.),
            Some(Hit::Tool(Action::Select(Panel::Focus)))
        );
        tools.hub.sharing = true;
        set(&mut ui, &tools, 1.2);
        assert_eq!(ui.motion.shape.w, 220.);
        assert_eq!(click(&ui, &tools, mode, CX + 75., 23.), None);
        tools.hub.sharing = false;
        ui.prefs.inline = true;
        set(&mut ui, &tools, 1.4);
        assert_eq!(ui.motion.shape.h, 0.);
        ui.prefs.inline = false;
    }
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
fn idle_edge_uses_home_and_hands_off_to_gtk_without_keyboard_focus() {
    let mut t = Tools::default();
    let mut ui = Ui {
        allowed: true,
        ..Ui::default()
    };
    t.hub.home = "last".into();
    t.hub.last = Panel::Launcher;
    assert_eq!(set(&mut ui, &t, 0.), Mode::Hidden);
    ui.edge_hover(true, 25., 1., true);
    assert_eq!(ui.clock.pulse.unwrap().x, 20.);
    let mode = set(&mut ui, &t, 1.);
    assert_eq!(mode, Mode::Panel(Panel::Launcher));
    assert!(ui.edge_panel_at(mode, CX, 90.));
    assert!(!ui.edge_panel_at(mode, 0., 90.));
    assert!(ui.right_click_closes_panel(mode, 385., 22.));
    assert!(ui.right_click_closes_panel(mode, CX, 90.));
    assert_eq!(
        click(&ui, &t, mode, 388., 22.),
        Some(Hit::Tool(Action::Hold))
    );
    assert_eq!(
        click(&ui, &t, mode, 248., 22.),
        Some(Hit::Tool(Action::Select(Panel::Files)))
    );
    ui.clock_hover(false, 0., 1.1, false);
    assert_eq!(set(&mut ui, &t, 1.6), mode);
    ui.edge_hover(false, 0., 1.7, false);
    ui.pointer(true, 1.8);
    assert_eq!(set(&mut ui, &t, 2.), mode);
    ui.pointer(false, 2.1);
    assert_eq!(set(&mut ui, &t, 2.49), mode);
    assert_eq!(set(&mut ui, &t, 2.51), Mode::Hidden);
    assert!(ui.panel.is_none() && !t.hub.keyboard);
    assert_eq!(t.hub.last, Panel::Launcher);
}

#[test]
fn edge_prefers_summaries_and_cancel_respects_clock_and_pins() {
    let mut t = Tools::default();
    let mut ui = Ui {
        allowed: true,
        ..Ui::default()
    };
    for (idle, panel) in [
        (Mode::Hidden, Panel::Files),
        (Mode::Live(Panel::Weather), Panel::Weather),
        (Mode::Live(Panel::Dashboard), Panel::Dashboard),
        (Mode::AiSummary, Panel::Usage),
        (Mode::Summary, Panel::Monitor),
    ] {
        ui.live = matches!(idle, Mode::Live(_)).then_some(panel);
        ui.ai_summary = panel == Panel::Usage;
        ui.prefs.idle_monitor = panel == Panel::Monitor;
        assert_eq!(set(&mut ui, &t, 0.), idle);
        ui.edge_hover(true, 0., 1., false);
        assert!(ui.clock.pulse.is_none());
        assert_eq!(set(&mut ui, &t, 1.), Mode::Panel(panel));
        ui.edge_hover(false, 0., 1.1, false);
        ui.pointer(true, 1.2);
        ui.clock.cancel_edge();
        assert_eq!(set(&mut ui, &t, 1.25), idle);
        ui.pointer(false, 1.3);
    }

    ui.prefs.idle_monitor = false;
    t.hub.home = "weather".into();
    ui.clock_hover(true, 0., 2., false);
    ui.edge_hover(true, 0., 2.1, false);
    ui.edge_hover(false, 0., 2.2, false);
    ui.clock.cancel_edge();
    assert_eq!(set(&mut ui, &t, 3.), Mode::Panel(Panel::Monitor));
    ui.clock_hover(false, 0., 3.1, false);
    assert_eq!(set(&mut ui, &t, 4.), Mode::Hidden);
    ui.edge_hover(true, 0., 4.1, false);
    assert_eq!(set(&mut ui, &t, 4.2), Mode::Panel(Panel::Weather));
    ui.panel = Some(Panel::Files);
    assert_eq!(set(&mut ui, &t, 4.25), Mode::Panel(Panel::Files));
    assert!(!ui.clock.active());
    ui.edge_hover(true, 0., 4.26, true);
    ui.clock.cancel_edge();
    assert_eq!(set(&mut ui, &t, 4.3), Mode::Panel(Panel::Files));
}

#[test]
fn summoned_player_takes_over_a_clock_hover_and_hands_off_to_gtk() {
    let t = Tools::default();
    let mut ui = player();
    ui.prefs.inline = false;
    ui.edge_hover(true, 0., 1., true);
    assert_eq!(set(&mut ui, &t, 1.), Mode::Compact);
    assert!(!ui.clock.active());

    // The primary clock may still be within its leave grace period.
    ui.clock_hover(true, -40., 1.1, true);
    ui.pointer(true, 1.15);
    ui.clock_hover(false, 0., 1.2, false);
    ui.summon_edge(25., 1.3, true);
    assert!(ui.clock.from_edge && !ui.hovering);
    assert_eq!(ui.clock.pulse.unwrap().x, 20.);
    ui.clock_hover(false, 0., 1.31, false);
    assert_eq!(set(&mut ui, &t, 2.), Mode::Expanded);
    ui.edge_hover(false, 0., 2.1, false);
    ui.pointer(true, 2.3);
    assert_eq!(set(&mut ui, &t, 3.), Mode::Expanded);
    ui.pointer(false, 3.1);
    assert_eq!(set(&mut ui, &t, 3.49), Mode::Expanded);
    assert_eq!(set(&mut ui, &t, 3.51), Mode::Compact);
    assert!(!ui.clock.active() && ui.panel.is_none() && !t.hub.keyboard);
    assert!(ui.track(3.51).unwrap().playing);
    // A Configure packet may reset the primary clock before its GTK leave.
    ui.pointer(true, 4.);
    ui.summon_edge(0., 4.1, false);
    assert_eq!(set(&mut ui, &t, 4.1), Mode::Expanded);
    ui.edge_hover(false, 0., 4.2, false);
    assert_eq!(set(&mut ui, &t, 4.61), Mode::Compact);
}

#[test]
fn summoned_edge_does_not_swap_an_open_preview_when_playback_changes() {
    let mut t = Tools::default();
    t.hub.home = "weather".into();
    let mut ui = Ui {
        allowed: true,
        ..Ui::default()
    };
    ui.clock_hover(true, 0., 1., false);
    assert_eq!(set(&mut ui, &t, 1.), Mode::Panel(Panel::Monitor));
    ui.summon_edge(0., 1.1, false);
    assert_eq!(set(&mut ui, &t, 1.1), Mode::Panel(Panel::Weather));
    ui.players.update(crate::model::Track::demo(), 1.15);
    assert_eq!(set(&mut ui, &t, 1.2), Mode::Compact);
    assert!(!ui.clock.active());
    ui.summon_edge(0., 1.3, false);
    assert_eq!(set(&mut ui, &t, 1.3), Mode::Expanded);
    ui.players.remove("demo");
    assert_eq!(set(&mut ui, &t, 1.4), Mode::Hidden);
    assert!(!ui.clock.active());
    ui.live = Some(Panel::Dashboard);
    ui.summon_edge(0., 1.5, false);
    assert_eq!(set(&mut ui, &t, 1.5), Mode::Panel(Panel::Dashboard));
    ui.clock.cancel_edge();
    assert_eq!(set(&mut ui, &t, 1.6), Mode::Live(Panel::Dashboard));
}

#[test]
fn summoned_edge_respects_privacy_interruptions_and_explicit_panels() {
    let mut t = Tools::default();
    let mut ui = player();
    ui.summon_edge(f64::NAN, 0., true);
    assert!(!ui.clock.active());
    ui.summon_edge(0., 1., true);
    t.hub.sharing = true;
    assert_eq!(set(&mut ui, &t, 1.1), Mode::Compact);
    assert!(!ui.clock.active());
    t.hub.sharing = false;
    assert_eq!(set(&mut ui, &t, 1.2), Mode::Compact);
    ui.summon_edge(0., 1.3, true);
    ui.notice = Some(Notice::demo());
    assert_eq!(set(&mut ui, &t, 1.4), Mode::Notice);
    assert!(!ui.clock.active());
    ui.notice = None;
    ui.panel = Some(Panel::Files);
    ui.summon_edge(0., 1.5, true);
    assert_eq!(set(&mut ui, &t, 1.5), Mode::Panel(Panel::Files));
    assert!(!ui.clock.active());
    ui.panel = None;
    ui.summon_edge(0., 1.6, true);
    ui.clock_hover(true, 0., 1.7, false);
    ui.clock.cancel_edge();
    assert!(ui.clock.active() && !ui.clock.from_edge);
    ui.clock_hover(false, 0., 1.8, false);
    assert_eq!(set(&mut ui, &t, 2.3), Mode::Compact);
}

#[test]
fn edge_yields_to_active_content_and_never_reopens_after_interruptions() {
    let mut t = Tools::default();
    let mut ui = player();
    ui.edge_hover(true, 0., 1., true);
    assert_eq!(set(&mut ui, &t, 1.), Mode::Compact);
    ui.toggle_pin(1.1);
    ui.edge_hover(true, 0., 1.2, true);
    ui.clock.cancel_edge();
    assert_eq!(set(&mut ui, &t, 1.2), Mode::Expanded);
    ui.preview(false, 1.3);
    for invalid in [f64::NAN, f64::INFINITY] {
        ui.edge_hover(true, invalid, 2., true);
        assert!(!ui.clock.active());
    }
    ui.drag = Some(0.5);
    ui.edge_hover(true, 0., 2., true);
    assert!(!ui.clock.active());
    ui.drag = None;
    ui.edge_hover(true, 0., 2.1, true);
    ui.notice = Some(Notice::demo());
    assert_eq!(set(&mut ui, &t, 2.2), Mode::Notice);
    ui.notice = None;
    assert_eq!(set(&mut ui, &t, 2.3), Mode::Hidden);
    ui.chat_badge = Some(crate::chat::Client::Wechat);
    ui.edge_hover(true, 0., 2.4, true);
    assert_eq!(set(&mut ui, &t, 2.4), Mode::ChatBadge);
    ui.chat_badge = None;
    assert!(!ui.clock.active());
    ui.indicator = crate::model::Indicator::new(1, "volume", 50, String::new());
    ui.edge_hover(true, 0., 2.41, true);
    assert_eq!(set(&mut ui, &t, 2.42), Mode::Indicator);
    assert!(!ui.clock.active());
    ui.indicator = None;
    ui.edge_hover(true, 0., 2.5, true);
    t.hub.sharing = true;
    assert_eq!(set(&mut ui, &t, 2.6), Mode::Hidden);
    t.hub.sharing = false;
    assert_eq!(set(&mut ui, &t, 2.7), Mode::Hidden);
}

#[test]
fn the_bridge_never_activates_a_card_or_crosses_another_row() {
    let mut ui = player();
    let tools = Tools::default();
    ui.notice = Some(Notice::demo());
    for (pair, y) in [
        (Pair::Player, 100.),
        (Pair::Mini, 30.),
        (Pair::Triple, 30.),
        (Pair::Notice(Side::Music), 50.),
        (Pair::Tools(Panel::Usage, Side::Focus), 116.),
    ] {
        let mut shape = Shape::presented(Mode::Notice, Layout::Pair(pair));
        shape.w *= 0.8;
        shape.h *= 0.75;
        let mid = CX + shape.seam.0 * shape.w;
        let y = y * 0.75;
        assert!(!shape.contains(mid, y));
        shape.split = 0.47;
        assert!(shape.contains(mid, y));
        assert!(shape.card_at(mid, y).is_none());
        ui.motion.shape = shape;
        assert_eq!(click(&ui, &tools, Mode::Notice, mid, y), None);
        let [Some(a), ..] = pair.cards(shape.radius) else {
            unreachable!()
        };
        assert!(!shape.contains(mid, (a.y + 1.) * 0.75));
        if pair == Pair::Triple {
            assert!(!shape.contains(mid, 57. * 0.75));
            assert!(shape.contains(mid, 100. * 0.75));
        }
        if matches!(pair, Pair::Notice(_)) {
            assert!(!shape.contains(mid, 100. * 0.75));
        }
        shape.fluid = false;
        assert!(!shape.contains(mid, y));
    }
}

#[test]
fn a_closing_gap_joins_at_the_waist_before_the_ends() {
    let mut s = Shape::presented(Mode::Expanded, Layout::Panorama);
    s.seam = Pair::Player.seam();
    s.split = 0.48;
    assert!(s.closing_gap_at(s.h * 0.5).is_none());
    assert!(s.closing_gap_at(3.).is_some());
    assert!(s.closing_gap_at(s.h - 3.).is_some());
    let mut ui = player();
    ui.motion.shape = s;
    let (mid, _, _) = s.merge_fade().unwrap();
    assert!(s.contains(mid, 90.));
    assert_eq!(
        click(&ui, &Tools::default(), Mode::Expanded, mid, 90.),
        None
    );
    s.split = 0.;
    assert!(s.merge_fade().is_none());
    assert!(s.closing_gap_at(0.).is_none());
}

#[test]
fn split_and_merge_move_the_gap_and_preserve_primary_hit_targets() {
    let mut ui = player();
    let mut t = Tools::default();
    ui.clock_hover(true, 0., 1., false);
    set(&mut ui, &t, 1.);
    t.hub.focus.started = true;
    ui.update_view(1.04, true, Some(&t.hub));
    let s = ui.motion.shape;
    assert!(s.split > 0. && s.split < 1.);
    let (sx, sy) = s.transform();
    let ctl = PlayerControls::new(s.layout).unwrap();
    let x = CX + (ctl.center + s.card_shift(0) - CX) * sx;
    let y = ctl.y * sy;
    assert_eq!(click(&ui, &t, Mode::Expanded, x, y), Some(Hit::Toggle));
    set(&mut ui, &t, 1.3);
    t.hub.focus.started = false;
    ui.update_view(1.32, true, Some(&t.hub));
    let s = ui.motion.shape;
    let (l, r) = s.closing_gap_at(80.).unwrap();
    assert!(!s.contains((l + r) / 2., 80.));
    assert!(s.contains(l - 2., 80.) && s.contains(r + 2., 80.));
    set(&mut ui, &t, 1.6);
    assert!(ui.motion.shape.closing_gap_at(80.).is_none());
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
        click(&ui, &t, m, 360., 30.),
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
fn usage_overview_leaves_only_settings_and_the_temporary_hover_pin() {
    let mut tools = Tools::default();
    let mut ui = Ui {
        allowed: true,
        panel: Some(Panel::Usage),
        ..Ui::default()
    };
    let mode = set(&mut ui, &tools, 0.);
    assert_eq!(click(&ui, &tools, mode, 392., 22.), None);
    assert_eq!(
        click(&ui, &tools, mode, 422., 22.),
        Some(Hit::Tool(Action::Settings))
    );
    tools.usage.records[0] = Some(crate::usage::Record::manual(68.));
    for split in [false, true] {
        tools.hub.focus.started = split;
        let mode = set(&mut ui, &tools, 1.);
        let (dx, dy) = if split { (-60., 8.) } else { (0., 0.) };
        let at = |x: f64| click(&ui, &tools, mode, x + dx, 22. + dy);
        assert_eq!(at(326.), Some(Hit::Tool(Action::More)));
        for x in [370., 380., 392.5, 402.] {
            assert_eq!(at(x), None);
        }
        for x in [405., 420., 435.] {
            assert_eq!(at(x), Some(Hit::Tool(Action::Settings)));
        }
    }
    tools.hub.focus.started = false;
    ui.panel = Some(Panel::Detail(0));
    let mode = set(&mut ui, &tools, 2.);
    assert_eq!(click(&ui, &tools, mode, 392., 22.), None);
    assert_eq!(
        click(&ui, &tools, mode, 422., 22.),
        Some(Hit::Tool(Action::Close))
    );

    ui.panel = None;
    ui.ai_summary = true;
    ui.clock_hover(true, 0., 3., false);
    let mode = set(&mut ui, &tools, 3.);
    assert_eq!(mode, Mode::Panel(Panel::Usage));
    assert_eq!(
        click(&ui, &tools, mode, 388., 22.),
        Some(Hit::Tool(Action::Hold))
    );
    assert_eq!(
        click(&ui, &tools, mode, 420., 22.),
        Some(Hit::Tool(Action::Settings))
    );
}

#[test]
fn right_click_closes_hover_headers_and_preserves_explicit_panel_toggle() {
    let mut ui = Ui {
        allowed: true,
        ai_summary: true,
        ..Ui::default()
    };
    let mut tools = Tools::default();
    let summary = set(&mut ui, &tools, 0.);
    assert_eq!(summary, Mode::AiSummary);
    assert_eq!(
        click(&ui, &tools, summary, CX, 21.),
        Some(Hit::Tool(Action::Select(Panel::Usage)))
    );
    assert!(!ui.right_click_closes_panel(summary, CX, 21.));

    ui.clock_hover(true, 0., 1., false);
    let hover = set(&mut ui, &tools, 1.);
    assert_eq!(hover, Mode::Panel(Panel::Usage));
    assert!(ui.right_click_closes_panel(hover, CX, 22.));
    assert!(!ui.right_click_closes_panel(hover, CX, 90.));
    tools.hub.focus.started = true;
    let split = set(&mut ui, &tools, 2.);
    assert!(ui.right_click_closes_panel(split, 360., 30.));
    assert!(!ui.right_click_closes_panel(split, 398., 30.));
    assert!(!ui.right_click_closes_panel(split, 455., 30.));

    ui.panel = Some(Panel::Usage);
    let pinned = set(&mut ui, &tools, 3.);
    assert!(ui.right_click_closes_panel(pinned, 360., 30.));
    assert!(ui.right_click_closes_panel(pinned, 180., 90.));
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
fn volume_drag_and_source_selection_follow_the_adaptive_card() {
    for pair in [false, true] {
        let mut ui = player();
        let mut tools = Tools::default();
        tools.hub.focus.started = pair;
        tools.hub.source_count = 2;
        tools.hub.source_name = "Player".into();
        ui.clock_hover(true, 0., 1., false);
        let mode = set(&mut ui, &tools, 1.);
        let shape = ui.motion.shape;
        let bar = VolumeBar::player(shape.layout).unwrap();
        for f in [0., 0.5, 1.] {
            let x = bar.x + bar.width * f;
            assert_eq!(click(&ui, &tools, mode, x, bar.y), Some(Hit::Volume(f)));
            assert_eq!(shape.volume_fraction(mode, x), Some(f));
        }
        assert_eq!(shape.volume_fraction(mode, 999.), Some(1.));
        assert_eq!(shape.volume_fraction(mode, -1.), Some(0.));
        let (x, y, w) = shape.source_switch().unwrap();
        assert_eq!(
            click(&ui, &tools, mode, x + w / 2., y),
            Some(Hit::Tool(Action::Source(1)))
        );
        tools.hub.source_count = 1;
        assert_eq!(
            click(&ui, &tools, mode, x + w / 2., y),
            (!pair).then_some(Hit::Tool(Action::Select(Panel::Music)))
        );
        ui.demo.as_mut().unwrap().volume = None;
        assert_eq!(click(&ui, &tools, mode, bar.x, bar.y), None);
        ui.volume_drag = Some(0.5);
        ui.clock_hover(false, 0., 1.1, false);
        assert_eq!(set(&mut ui, &tools, 2.), Mode::Expanded);
        ui.stop_drag();
        assert_eq!(set(&mut ui, &tools, 2.1), Mode::Compact);
    }
}

#[test]
fn music_panel_maps_slider_and_pages_without_stealing_menu_or_intersecting_rows() {
    for pair in [false, true] {
        let mut ui = player();
        let mut tools = Tools::default();
        tools.hub.focus.started = pair;
        tools.hub.manual_source = true;
        ui.panel = Some(Panel::Music);
        let mode = set(&mut ui, &tools, 1.);
        let s = ui.motion.shape;
        assert_eq!(
            matches!(
                s.layout,
                Layout::Pair(Pair::Tools(Panel::Music, Side::Focus))
            ),
            pair
        );
        let (dx, dy) = if pair { (-60., 8.) } else { (0., 0.) };
        let bar = VolumeBar::PANEL;
        let x = dx + bar.x + bar.width / 2.;
        assert_eq!(
            click(&ui, &tools, mode, dx + 100., dy + 56.),
            Some(Hit::Tool(Action::Source(0)))
        );
        assert_eq!(
            click(&ui, &tools, mode, x, dy + bar.y),
            Some(Hit::Volume(0.5))
        );
        assert_eq!(s.volume_fraction(mode, x), Some(0.5));
        tools.hub.more_cursor = Some(0);
        assert!(!matches!(
            click(&ui, &tools, mode, x, dy + bar.y),
            Some(Hit::Volume(_))
        ));
        tools.hub.more_cursor = None;
        ui.demo.as_mut().unwrap().volume = None;
        assert_eq!(click(&ui, &tools, mode, x, dy + bar.y), None);
        assert_eq!(click(&ui, &tools, mode, dx + 390., dy + 190.), None);
        tools.hub.media.entries = vec![Default::default(); 4];
        assert_eq!(
            click(&ui, &tools, mode, dx + 390., dy + 190.),
            Some(Hit::Tool(Action::Next))
        );
        tools.hub.page(Panel::Music, 1);
        tools.hub.cursor = 2;
        tools.normalize_panel(Panel::Music);
        assert_eq!(tools.hub.cursor, 0);
        assert_eq!(
            click(&ui, &tools, mode, dx + 300., dy + 190.),
            Some(Hit::Tool(Action::Prev))
        );
    }
}

#[test]
fn shuffle_and_loop_match_visible_capabilities() {
    for layout in [
        Layout::Standard,
        Layout::Panorama,
        Layout::Liquid,
        Layout::Spectrum,
        Layout::Pair(Pair::Spectrum),
    ] {
        let s = Shape::presented(Mode::Expanded, layout);
        let (shuffle, repeat, y) = s.transport_options().unwrap();
        let mut track = Track::demo();
        assert_eq!(
            s.player_hit(&track, shuffle, y),
            Some(Hit::Tool(Action::Shuffle))
        );
        assert_eq!(
            s.player_hit(&track, repeat, y),
            Some(Hit::Tool(Action::Repeat))
        );
        track.shuffle = None;
        track.repeat.clear();
        assert_eq!(s.player_hit(&track, shuffle, y), None);
        assert_eq!(s.player_hit(&track, repeat, y), None);
    }
}

#[test]
fn all_music_layouts_share_capability_checks_and_seek_coordinates() {
    let mut ui = player();
    let mut t = Tools::default();
    ui.clock_hover(true, 0., 1., false);
    for (theme, timer, layout) in [
        (Theme::Liquid, false, Layout::Liquid),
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
fn pin_holds_playback_through_notifications_but_not_lock_or_new_owner() {
    let mut ui = player();
    let mut tools = Tools::default();
    ui.clock_hover(true, 0., 1., false);
    for (theme, duet, spectrum) in [
        (Theme::Liquid, false, false),
        (Theme::Adaptive, true, false),
        (Theme::Vinyl, false, false),
        (Theme::Glass, false, false),
        (Theme::Liquid, false, true),
    ] {
        tools.hub.style.theme = theme;
        tools.hub.focus.started = duet;
        tools.hub.style.spectrum_enabled = spectrum;
        let m = set(&mut ui, &tools, 1.);
        let (x, y) = ui.motion.shape.pin_center();
        assert_eq!(click(&ui, &tools, m, x, y), Some(Hit::Tool(Action::Hold)));
        if spectrum {
            let ctl = PlayerControls::new(Layout::Spectrum).unwrap();
            assert_eq!(click(&ui, &tools, m, ctl.center, ctl.y), Some(Hit::Toggle));
            assert_eq!(
                click(&ui, &tools, m, ctl.seek_x + ctl.seek_w / 2., ctl.seek_y),
                Some(Hit::Seek(0.5))
            );
        }
    }
    ui.toggle_pin(1.);
    ui.clock_hover(false, 0., 1.1, false);
    ui.pointer(false, 1.1);
    assert_eq!(set(&mut ui, &tools, 3.), Mode::Expanded);
    ui.notice = Some(Notice::demo());
    assert_eq!(set(&mut ui, &tools, 4.), Mode::Notice);
    ui.notice = None;
    assert_eq!(set(&mut ui, &tools, 5.), Mode::Expanded);
    ui.toggle_pin(5.);
    assert_eq!(set(&mut ui, &tools, 6.), Mode::Compact);
    ui.toggle_pin(7.);
    ui.demo.as_mut().unwrap().owner = "different".into();
    set(&mut ui, &tools, 8.);
    assert!(ui.pinned.is_none());
    ui.toggle_pin(9.);
    ui.allowed = false;
    assert_eq!(set(&mut ui, &tools, 10.), Mode::Hidden);
    assert!(ui.pinned.is_none());
}

#[test]
fn snooze_targets_stay_inside_each_notification_not_the_side_card() {
    let mut ui = player();
    let mut t = Tools::default();
    ui.notice = Some(Notice {
        serial: 77,
        ..Notice::demo()
    });
    for (theme, focus) in [
        (Theme::Black, false),
        (Theme::Vinyl, false),
        (Theme::Adaptive, false),
        (Theme::Adaptive, true),
    ] {
        t.hub.style.theme = theme;
        t.hub.focus.started = focus;
        let m = set(&mut ui, &t, 1.);
        for (delay, x, y, _) in ui.motion.shape.snooze_buttons() {
            assert!(ui.motion.shape.contains(x, y));
            assert_eq!(
                click(&ui, &t, m, x, y),
                Some(Hit::Tool(Action::Later(77, delay)))
            );
        }
    }
    t.hub.reminders.lights = true;
    t.hub.reminders.mark(crate::chat::Client::Wechat, 2);
    t.hub.reminders.schedule(Notice::demo(), 10, 100, false);
    use crate::inbox::{Command, Screen};
    assert_eq!(
        t.hit(Panel::Inbox, 221., 54.),
        Some(Action::Inbox(Command::Show(Screen::Later)))
    );
    assert_eq!(
        t.hit(Panel::Inbox, 376., 54.),
        Some(Action::Inbox(Command::Indicators))
    );
}
#[test]
fn real_geometry_keeps_card_gaps_transparent_while_animating() {
    let mut ui = player();
    ui.prefs.scale = MAX_SCALE;
    ui.prefs.notice_scale = MAX_SCALE;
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
        assert!(s.h * MAX_SCALE <= HEIGHT as f64);
        for y in (0..s.h as usize).step_by(4) {
            let y = y as f64 + 0.5;
            let mut previous = None;
            for (l, r) in s.spans(y).into_iter().flatten() {
                assert!(
                    (l - CX).abs() * MAX_SCALE <= SURFACE_WIDTH as f64 / 2. + 0.01
                        && (r - CX).abs() * MAX_SCALE <= SURFACE_WIDTH as f64 / 2. + 0.01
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
fn compact_expanded_and_alert_sizes_follow_their_own_settings() {
    let mut ui = player();
    let t = Tools::default();
    ui.prefs.inline = false;
    assert_eq!(set(&mut ui, &t, 0.), Mode::Compact);
    assert_eq!(ui.motion.shape.scale, 1.);
    ui.clock_hover(true, 0., 1., true);
    ui.update_view(1.02, true, Some(&t.hub));
    assert!((1.0..1.25).contains(&ui.motion.shape.scale));
    assert_eq!(set(&mut ui, &t, 2.), Mode::Expanded);
    let shape = ui.motion.shape;
    assert_eq!(shape.scale, 1.25);
    assert_eq!((shape.w * shape.scale).round(), 548.);
    ui.notice = Some(Notice::demo());
    assert_eq!(set(&mut ui, &t, 3.), Mode::Notice);
    assert_eq!(ui.motion.shape.scale, 1.15);
    ui.prefs.compact_scale = 0.85;
    ui.prefs.notice_scale = 1.35;
    ui.prefs.scale = 1.4;
    for mode in [
        Mode::Live(Panel::Focus),
        Mode::Compact,
        Mode::ChatBadge,
        Mode::AiSummary,
        Mode::Summary,
    ] {
        assert_eq!(ui.prefs.scale_for(mode), 0.85);
    }
    for mode in [
        Mode::Notice,
        Mode::Toast(Panel::Files),
        Mode::AiAlert(0),
        Mode::Indicator,
    ] {
        assert_eq!(ui.prefs.scale_for(mode), 1.35);
    }
    for mode in [
        Mode::Expanded,
        Mode::Panel(Panel::Files),
        Mode::Panel(Panel::Usage),
        Mode::Panel(Panel::Detail(2)),
    ] {
        assert_eq!(ui.prefs.scale_for(mode), 1.4);
    }
}

#[test]
fn projection_keeps_hits_and_seek_in_sync_on_narrow_displays() {
    let mut ui = player();
    let mut t = Tools::default();
    t.hub.focus.started = true;
    ui.clock_hover(true, 0., 1., false);
    for available in [
        Surface::MAX,
        Surface {
            width: 533,
            height: 281,
        },
        Surface {
            width: 382,
            height: 167,
        },
    ] {
        ui.prefs.available = available;
        for scale in [0.85, 1., 1.2, 1.25, 1.4, 1.6] {
            ui.prefs.scale = scale;
            let surface = ui.prefs.surface();
            assert!(surface.width <= available.width && surface.height <= available.height);
            let mode = set(&mut ui, &t, 2.);
            let s = ui.motion.shape;
            let p = surface.project(s);
            let player = PlayerControls::new(s.layout).unwrap();
            let at = |x, y| {
                let (lx, ly) = p.coords(p.x(x), y * p.scale);
                click(&ui, &t, mode, lx, ly)
            };
            assert_eq!(at(player.center, player.y), Some(Hit::Toggle));
            assert_eq!(at(327., 80.), None);
            assert_eq!(at(400., 80.), Some(Hit::Companion(Side::Focus)));
            let seek = p.x(player.seek_x) + player.seek_w * 0.6 * p.scale;
            assert!((s.fraction(p.coords(seek, 0.).0) - 0.6).abs() < 1e-9);
            for layout in [
                Layout::Standard,
                Layout::Panorama,
                Layout::Vinyl,
                Layout::Pair(Pair::Tools(Panel::Usage, Side::Music)),
            ] {
                let mut panel = Shape::presented(Mode::Panel(Panel::Usage), layout);
                panel.scale = scale;
                let projected = surface.project(panel);
                assert!(panel.h * projected.scale <= surface.height as f64 + 1e-6);
                if available == Surface::MAX {
                    assert_eq!(projected.scale, scale);
                }
                for y in 0..panel.h as usize {
                    for (l, r) in panel.spans(y as f64).into_iter().flatten() {
                        assert!(
                            projected.x(l) >= -1e-6
                                && projected.x(r) <= surface.width as f64 + 1e-6
                        );
                    }
                }
            }
        }
    }
}
#[test]
fn spectrum_keeps_the_focus_card_when_expanding_and_preserves_player_actions() {
    let mut ui = player();
    let mut t = Tools::default();
    t.hub.style.spectrum_enabled = true;
    t.hub.focus.started = true;
    set(&mut ui, &t, 0.);
    assert_eq!(ui.motion.shape.layout, Layout::Pair(Pair::Mini));
    ui.clock_hover(true, 0., 1., false);
    let mode = set(&mut ui, &t, 1.);
    let shape = ui.motion.shape;
    assert_eq!(shape.layout, Layout::Pair(Pair::Spectrum));
    assert!(shape.layout.has_spectrum());
    let ctl = PlayerControls::new(shape.layout).unwrap();
    for available in [
        Surface::MAX,
        Surface {
            width: 501,
            height: 213,
        },
    ] {
        for scale in [0.85, 1.25, 1.6] {
            let projection = available.project(Shape { scale, ..shape });
            let at = |x, y| {
                let (lx, ly) = projection.coords(projection.x(x), y * projection.scale);
                click(&ui, &t, mode, lx, ly)
            };
            let (x, y) = shape.pin_center();
            assert_eq!(at(x, y), Some(Hit::Tool(Action::Hold)));
            assert_eq!(at(ctl.center, ctl.y), Some(Hit::Toggle));
            assert_eq!(at(ctl.center - ctl.gap, ctl.y), Some(Hit::Previous));
            assert_eq!(at(ctl.center + ctl.gap, ctl.y), Some(Hit::Next));
            assert_eq!(
                at(ctl.center - 151., ctl.y),
                Some(Hit::Tool(Action::Shuffle))
            );
            assert_eq!(
                at(ctl.center + 151., ctl.y),
                Some(Hit::Tool(Action::Repeat))
            );
            let mid = ctl.seek_x + ctl.seek_w / 2.;
            assert!(matches!(at(mid,ctl.seek_y),Some(Hit::Seek(f)) if (f-0.5).abs()<1e-8));
            assert_eq!(at(398., 110.), None);
            assert_eq!(at(458., 110.), Some(Hit::Companion(Side::Focus)));
        }
    }
    t.hub.style.duet = false;
    assert_eq!(t.hub.layout(mode, true), Layout::Spectrum);
    t.hub.style.duet = true;
    t.hub.focus.started = false;
    assert_eq!(t.hub.layout(mode, true), Layout::Spectrum);
    t.hub.focus.started = true;
    t.hub.sharing = true;
    assert_eq!(t.hub.layout(mode, true), Layout::Panorama);
}

#[test]
fn paired_input_and_clipping_follow_the_configured_corner_radius() {
    let mut shape = Shape::presented(
        Mode::Panel(Panel::Files),
        Layout::Pair(Pair::Tools(Panel::Files, Side::Music)),
    );
    for radius in [8., 40.] {
        shape.radius = radius;
        let hit = radius == 8.;
        assert_eq!(shape.contains(6., 14.), hit);
        assert_eq!(shape.card_at(6., 14.).is_some(), hit);
        assert_eq!(shape.contains(410., 14.), hit);
        assert!(!shape.contains(398., 100.));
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
