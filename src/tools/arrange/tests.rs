use super::*;
use crate::{
    hub::Entry,
    model::{Layout, Mode, Pair, Shape, Side},
    usage::Record,
};

fn fixture() -> Tools {
    let mut tools = Tools::default();
    let h = &mut tools.hub;
    h.at = 10;
    h.style.duet = false;
    h.dashboard.configure(false, |_, rank| rank);
    h.dashboard.set_layout("grid", "auto");
    h.focus.action(0, 10);
    h.calendar = true;
    h.agenda.entries.push(Entry::new("evt", "meeting", "", 60));
    h.progress = true;
    h.transfers
        .entries
        .push(Entry::new("copy", "private.zip", "", 10));
    tools.usage.records[1] = Some(Record::manual(35.));
    tools.shelf.paths.push("secret.pdf".into());
    tools.sync_dashboard_sources(false);
    tools
}
fn centre(b: &Board, i: usize) -> (f64, f64) {
    let (x, y, w, h) = b.rect(i);
    (x + w / 2., y + h / 2.)
}
fn grab(t: &mut Tools, i: usize) -> (f64, f64) {
    let b = t.dashboard();
    let (x, y) = centre(&b, i);
    t.begin_card(b.visible()[i], x, y);
    assert!(t.arrange.drag.is_some());
    (x, y)
}

#[test]
fn click_reorders_only_after_threshold_and_discloses_just_widget_keys() {
    let mut t = fixture();
    let b = t.dashboard();
    let start = grab(&mut t, 0);
    assert_eq!(t.finish_card(Some(start), 2.), Drop::Click);
    grab(&mut t, 0);
    t.drag_card(Some(centre(&b, 1)), 24., 1.);
    assert_eq!(
        t.arrange.drag.as_ref().unwrap().target(&b),
        Some(Panel::Agenda)
    );
    assert_eq!(
        t.finish_card(Some(centre(&b, 1)), 24.),
        Drop::Save(
            Panel::Focus,
            "agenda,focus,transfers,ai,files,monitor".into()
        )
    );
    grab(&mut t, 0);
    t.drag_card(Some(centre(&b, 1)), 24., 2.);
    assert_eq!(t.finish_card(Some(start), 1.), Drop::Cancel);
    grab(&mut t, 2);
    assert_eq!(t.finish_card(None, 50.), Drop::Cancel);
    assert_eq!(t.dashboard().panels, b.panels);
}

#[test]
fn page_switch_requires_one_continuous_dwell_then_a_valid_drop() {
    let mut t = fixture();
    let b = t.dashboard();
    let pager = Some(centre(&b, b.visible().len()));
    grab(&mut t, 0);
    t.drag_card(pager, 40., 1.);
    assert!(t.update_card_page(1.4));
    t.drag_card(None, 60., 1.5);
    assert!(!t.update_card_page(1.6));
    assert_eq!(t.dashboard().page, 0);
    t.drag_card(pager, 60., 2.);
    assert!(!t.update_card_page(2.56));
    assert_eq!(t.dashboard().page, 1);
    t.drag_card(pager, 60., 2.7);
    assert!(!t.update_card_page(4.));
    assert_eq!(t.dashboard().page, 1);
    let finish = centre(&t.dashboard(), 1);
    assert_eq!(
        t.finish_card(Some(finish), 100.),
        Drop::Save(
            Panel::Focus,
            "agenda,transfers,ai,files,monitor,focus".into()
        )
    );
    grab(&mut t, 1);
    t.drag_card(pager, 40., 5.);
    t.update_card_page(5.6);
    assert_eq!(t.dashboard().page, 0);
    t.cancel_card();
    assert_eq!(t.dashboard().page, 1);
}

#[test]
fn reflow_or_sharing_cancels_press_before_it_can_retarget() {
    let mut t = fixture();
    let p = grab(&mut t, 1);
    t.hub.agenda.clear();
    assert!(!t.card_still_valid());
    assert_eq!(t.finish_card(Some(p), 2.), Drop::Cancel);
    grab(&mut t, 0);
    t.hub.sharing = true;
    assert!(!t.card_still_valid());
    assert_eq!(t.finish_card(Some(p), 45.), Drop::Cancel);
    assert!(!t.wait_for_layout(Panel::Focus, 2.));
    t.hub.sharing = false;
    t.hub.more_cursor = Some(0);
    t.begin_card(Panel::Agenda, p.0, p.1);
    assert!(t.arrange.drag.is_none());
}

#[test]
fn keyboard_order_across_groups_tracks_focus_after_confirmed_save() {
    let mut t = fixture();
    let b = t.dashboard();
    assert_eq!(b.shift_card(0, -1), None);
    assert_eq!(b.shift_card(4, 1), None);
    let (panel, order) = b.shift_card(3, 1).unwrap();
    assert_eq!(panel, Panel::Usage);
    assert_eq!(order, "focus,agenda,transfers,files,ai,monitor");
    assert!(t.wait_for_layout(panel, 4.));
    assert!(!t.wait_for_layout(panel, 4.1));
    t.hub.dashboard.configure(false, |k, n| match k {
        "dashboardAi" => 6.,
        "dashboardFiles" => 5.,
        _ => n,
    });
    t.layout_saved("order", 4.2);
    assert_eq!((t.hub.dashboard.page, t.hub.cursor), (1, 0));
    assert_eq!(t.dashboard().visible()[0], panel);
    assert!(!t.expire_layout_message(5.));
    assert!(t.expire_layout_message(6.));
    assert!(t.arrange.feedback.is_none());
    assert!(t.wait_for_layout(panel, 7.));
    assert!(t.expire_layout_message(9.1));
    t.layout_saved("order", 9.2);
    assert_eq!(t.arrange.feedback.unwrap().0, "布局未保存");
}

#[test]
fn companion_and_timer_buttons_are_not_draggable_and_feature_toggles() {
    let mut t = fixture();
    t.hub.dashboard.set_layout("auto", "focus");
    assert_eq!(t.feature_key(Panel::Focus), "auto");
    assert_eq!(t.feature_key(Panel::Files), "files");
    let (x, y, _) = t.dashboard().focus_button(0).unwrap();
    t.begin_card(Panel::Focus, x, y);
    assert!(t.arrange.drag.is_none());
    t.hub.style.duet = true;
    t.hub.dashboard.set_layout("compact", "focus");
    assert_eq!(t.feature_key(Panel::Focus), "focus");
    let mode = Mode::Panel(Panel::Dashboard);
    let shape = Shape::presented(mode, t.hub.layout(mode, false));
    assert_eq!(
        shape.layout,
        Layout::Pair(Pair::Tools(Panel::Dashboard, Side::Focus))
    );
    assert!(shape.panel_coords(448., 100.).is_none());
    let b = t.dashboard();
    assert!(!b.panels.contains(&Panel::Focus));
    assert!(!b.paged());
    let (x, y) = centre(&b, 0);
    assert_eq!(shape.panel_coords(x - 60., y + 8.), Some((x, y)));
    let (_, order) = b.shift_card(0, 1).unwrap();
    assert!(!order.contains("focus"));
}
