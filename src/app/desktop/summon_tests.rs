use super::*;

#[test]
fn cross_display_summon_preserves_explicit_tools_and_only_keys_request_focus() {
    let mut tools = Tools::default();
    tools.hub.home = "monitor".into();
    tools.hub.keyboard = true;
    tools.hub.editing = true;
    tools.hub.query = "sample query".into();
    tools.hub.clips.page = 2;
    tools.hub.weather.page = 4;
    tools.hub.dashboard.page = 1;
    tools.shelf.paths.push("sample.png".into());
    tools.shelf.preview = Some(0);
    for panel in [
        Panel::Clipboard,
        Panel::Weather,
        Panel::Dashboard,
        Panel::Files,
        Panel::Inbox,
        Panel::Detail(1),
    ] {
        let ui = Ui {
            allowed: true,
            panel: Some(panel),
            ..Ui::default()
        };
        for (source, keyboard) in [("clock", false), ("keys", true)] {
            let request = summon(&ui, &tools, false, source, "").unwrap();
            assert_eq!(request.open, None, "do not navigate on top of {panel:?}");
            assert_eq!(request.keyboard, keyboard);
        }
    }
    assert!(tools.hub.keyboard && tools.hub.editing);
    assert_eq!(tools.hub.query, "sample query");
    assert_eq!(tools.hub.clips.page, 2);
    assert_eq!(tools.hub.weather.page, 4);
    assert_eq!(tools.hub.dashboard.page, 1);
    assert_eq!(tools.shelf.preview, Some(0));
}

#[test]
fn summon_without_an_explicit_tool_uses_the_configured_home() {
    let mut ui = Ui {
        allowed: true,
        ..Ui::default()
    };
    let mut tools = Tools::default();
    tools.hub.tabs = vec![Panel::Files, Panel::Weather];
    tools.hub.home = "last".into();
    tools.hub.last = Panel::Weather;
    let keys = summon(&ui, &tools, false, "keys", "").unwrap();
    assert_eq!(keys.open, Some(Panel::Weather));
    assert!(keys.keyboard);
    // Hover is temporary. It must not prevent an explicit open or become
    // the saved home when Shell moves the island.
    ui.clock_hover(true, 0., 1., false);
    assert_eq!(ui.update(1.1, false).0, Mode::Panel(Panel::Monitor));
    let clock = summon(&ui, &tools, false, "clock", "").unwrap();
    assert_eq!(clock.open, Some(Panel::Weather));
    assert!(!clock.keyboard);
    tools.hub.tabs = vec![Panel::Files];
    assert_eq!(
        summon(&ui, &tools, false, "keys", "").unwrap().open,
        Some(Panel::Files)
    );
}

#[test]
fn cross_display_summon_rejects_obscured_busy_and_invalid_requests() {
    let mut ui = Ui::default();
    let mut tools = Tools::default();
    let blocked = |ui: &Ui, tools: &Tools| {
        for source in ["keys", "clock"] {
            assert!(summon(ui, tools, false, source, "").is_none());
        }
    };
    blocked(&ui, &tools);
    ui.allowed = true;
    tools.hub.sharing = true;
    blocked(&ui, &tools);
    tools.hub.sharing = false;
    ui.notice = Some(Notice::demo());
    blocked(&ui, &tools);
    ui.notice = None;
    ui.indicator = Indicator::new(3, "volume", 50, String::new());
    blocked(&ui, &tools);
    ui.indicator = None;
    ui.volume_drag = Some(0.5);
    blocked(&ui, &tools);
    ui.stop_drag();
    tools.shelf.dragging = true;
    blocked(&ui, &tools);
    tools.shelf.dragging = false;
    tools.launcher.drag = Some((0, 1., 2.));
    blocked(&ui, &tools);
    tools.launcher.drag = None;
    assert!(summon(&ui, &tools, true, "keys", "").is_none());
    for (id, data) in [("", ""), ("toggle", ""), ("clock", "files"), ("keys", "on")] {
        assert!(summon(&ui, &tools, false, id, data).is_none());
    }
    assert!(summon(&ui, &tools, false, "keys", "").is_some());
}
