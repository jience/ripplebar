use super::*;
use crate::{
    model::{Mode, Notice, Ui},
    tools::{Shelf, Tools},
};
#[test]
fn timer_resumes_without_counting_pauses_and_skips_breaks() {
    let mut f = Focus {
        work: 1500,
        rest: 300,
        ..Default::default()
    };
    f.reset();
    f.action(0, 100);
    assert!(!f.tick(200));
    f.action(0, 210);
    assert!(!f.running);
    f.tick(900);
    assert_eq!(f.total, 110);
    f.action(0, 910);
    f.action(1, 920);
    assert_eq!(f.seconds, 1680);
    assert!(f.tick(2600));
    assert_eq!(f.total, 1800);
    assert!(f.on_break && !f.started);
    assert_eq!(f.seconds, 300);
    f.action(0, 2601);
    assert!(f.tick(2901));
    assert_eq!(f.total, 1800);
    assert_eq!(f.seconds, 1500);
    assert!(!f.tick(2902));
}
#[test]
fn timer_does_not_underflow_and_can_stop() {
    let mut f = Focus {
        work: 600,
        rest: 60,
        ..Default::default()
    };
    f.reset();
    f.action(0, 100);
    f.tick(98);
    assert_eq!(f.seconds, 600);
    f.action(2, 200);
    assert!(!f.running);
    assert_eq!(f.seconds, 600);
}
#[test]
fn tab_geometry_and_visibility() {
    let mut tools = Tools::default();
    for (i, p) in TABS.into_iter().enumerate() {
        assert_eq!(Panel::parse(p.key()), Some(p));
        if i < 3 {
            let x = 112. + 68. * i as f64;
            assert_eq!(tools.hit(Panel::Files, x, 20.), Some(Action::Select(p)));
        }
    }
    assert_eq!(tools.hit(Panel::Files, 307., 20.), Some(Action::More));
    for panel in TABS {
        assert_eq!(tools.hit(panel, 420., 22.), Some(Action::Settings));
        assert_eq!(tools.hit(panel, 388., 22.), None);
        tools.hub.toggle_more(panel);
        assert_eq!(tools.hit(panel, 420., 22.), Some(Action::Settings));
        assert_eq!(tools.hub.menu_items(panel).count(), TABS.len() - 3);
        for ((item, x, y, height), expected) in tools.hub.menu_items(panel).zip(&TABS[3..]) {
            assert_eq!(item, *expected);
            assert!(
                y + height <= crate::model::Shape::for_mode(crate::model::Mode::Panel(panel)).h
            );
            assert_eq!(
                tools.hit(panel, x + 80., y + height / 2.),
                Some(Action::Select(item))
            );
        }
        tools.hub.toggle_more(panel);
        assert_eq!(tools.hub.more_cursor, None);
    }
    tools.hub.tabs = vec![Panel::Agenda, Panel::Usage];
    assert_eq!(tools.hub.default_panel(), Panel::Agenda);
    assert_eq!(tools.hub.next(Panel::Agenda, -1), Panel::Usage);
    assert_eq!(tools.hub.next(Panel::Usage, 1), Panel::Agenda);
    tools.hub.home = "last".into();
    tools.hub.last = Panel::Usage;
    assert_eq!(tools.hub.default_panel(), Panel::Usage);
    assert_eq!(tools.hit(Panel::Usage, 420., 21.), Some(Action::Settings));
}
#[test]
fn short_navigation_and_reranked_tools_are_direct() {
    let mut t = Tools::default();
    t.hub.tabs = vec![
        Panel::Usage,
        Panel::Clipboard,
        Panel::Files,
        Panel::Transfers,
    ];
    assert_eq!(
        t.hit(Panel::Usage, 110., 20.),
        Some(Action::Select(Panel::Usage))
    );
    assert_eq!(
        t.hit(Panel::Usage, 308., 20.),
        Some(Action::Select(Panel::Transfers))
    );
    t.hub.toggle_more(Panel::Usage);
    assert_eq!(t.hub.more_cursor, None);
    t.hub.tabs.push(Panel::Monitor);
    t.hub.toggle_more(Panel::Monitor);
    assert_eq!(t.hub.more_cursor, Some(1));
    assert_eq!(
        t.hit(Panel::Monitor, 310., 57.),
        Some(Action::Select(Panel::Monitor))
    );
    assert_eq!(t.hit(Panel::Monitor, 310., 88.), None);
    assert_eq!(t.hit(Panel::Monitor, 415., 21.), Some(Action::Settings));
}
#[test]
fn open_menu_captures_input_and_single_pages_hide_paging_controls() {
    let mut t = Tools::default();
    t.shelf.paths.push("example.pdf".into());
    assert_eq!(t.hit(Panel::Files, 108., 93.), Some(Action::Tile(0)));
    assert_eq!(t.hit(Panel::Files, 103., 194.), None);
    t.hub.toggle_more(Panel::Files);
    assert_eq!(
        t.hit(Panel::Files, 108., 93.),
        Some(Action::Select(Panel::Monitor))
    );
    assert_eq!(
        t.hit(Panel::Files, 360., 158.),
        Some(Action::Select(Panel::Launcher))
    );
    assert_eq!(
        t.hit(Panel::Files, 112., 193.),
        Some(Action::Select(Panel::Weather))
    );
    assert_eq!(
        t.hit(Panel::Files, 360., 193.),
        Some(Action::Select(Panel::Dashboard))
    );
    assert_eq!(t.hit(Panel::Files, 256., 193.), None);
    assert_eq!(t.hit(Panel::Files, 310., 20.), Some(Action::More));
    t.hub.toggle_more(Panel::Files);
    assert_eq!(t.hit(Panel::Files, 108., 93.), Some(Action::Tile(0)));
    t.shelf.change(Action::Clear);
    assert_eq!(t.hit(Panel::Files, 256., 193.), Some(Action::Undo));
    use crate::inbox::Command;
    assert_eq!(
        t.hit(Panel::Inbox, 385., 193.),
        Some(Action::Inbox(Command::Setup))
    );
    t.hub.history_enabled = true;
    for i in 0..4 {
        t.hub
            .record_app(&format!("app{i}\tExample"), "News\tText", 20);
    }
    assert_eq!(
        t.hit(Panel::Inbox, 413., 193.),
        Some(Action::Inbox(Command::Turn(1)))
    );
}
#[test]
fn visual_changes_preserve_unstarted_timer_adjustments() {
    let mut f = Hub::default().focus;
    f.adjust(7);
    f.configure(1500, 600);
    assert_eq!(f.seconds, 1920);
    f.configure(2100, 600);
    assert_eq!(f.seconds, 2100);
    f.started = true;
    f.configure(1800, 600);
    assert_eq!(f.seconds, 2100);
}
#[test]
fn switching_and_animation_never_exceed_the_wayland_surface() {
    use crate::model::{CX, HEIGHT, MAX_SCALE, SURFACE_WIDTH};
    for speed in [0.5, 1., 2.] {
        let mut ui = Ui {
            allowed: true,
            ..Ui::default()
        };
        ui.motion.speed = speed;
        ui.prefs.scale = MAX_SCALE;
        for (idx, tab) in TABS.into_iter().enumerate() {
            ui.panel = Some(tab);
            for f in 0..65 {
                ui.update(idx as f64 * 1.3 + f as f64 / 60., true);
                let s = ui.motion.shape;
                assert!(s.h * MAX_SCALE <= HEIGHT as f64);
                assert!(s.half_width(0.) * MAX_SCALE <= SURFACE_WIDTH as f64 / 2.);
                assert!(s.half_width(0.) * 1.2 <= CX);
            }
        }
    }
}
#[test]
fn clips_filter_pin_and_purge() {
    let mut h = Hub::default();
    for i in 0..10 {
        h.clips
            .update(Entry::new(&i.to_string(), &format!("note {i}"), "", 0));
    }
    h.clips.entries[5].starred = true;
    assert_eq!(h.row(Panel::Clipboard, 0).unwrap().id, "4");
    h.page(Panel::Clipboard, 99);
    assert_eq!(h.clips.page, 3);
    h.query = "NOTe 2".into();
    h.page(Panel::Clipboard, 0);
    assert_eq!(h.row(Panel::Clipboard, 0).unwrap().id, "2");
    h.purge();
    assert!(h.clips.entries.is_empty() && h.query.is_empty());
}
#[test]
fn history_filters_duplicates_and_redacts() {
    use crate::inbox::Command;
    let mut h = Hub::default();
    let record =
        |h: &mut Hub, body: &str, at| h.record_app("app\tExample", &format!("Sample\t{body}"), at);
    record(&mut h, "example", 20);
    assert!(!h.inbox_view().empty.is_empty());
    h.history_enabled = true;
    record(&mut h, "example", 21);
    record(&mut h, "example", 23);
    assert!(!h.inbox_view().items[0].meta.contains('×'));
    record(&mut h, "another", 25);
    let view = h.inbox_view();
    assert!(view.items[0].meta.starts_with("×2"));
    h.manage_inbox(view.items[0].command, 25);
    assert_eq!(
        h.inbox_view()
            .items
            .iter()
            .filter(|r| matches!(r.command, Command::Read(_)))
            .count(),
        2
    );
    h.purge();
    h.privacy = true;
    record(&mut h, "private", 33);
    assert!(!h.inbox_view().items[0].description().contains("private"));
    h.sharing = true;
    h.record_app("other\tSecond", "sample\texample", 34);
    assert!(!h.inbox_view().items.iter().any(|r| r.title == "Second"));
}
#[test]
fn multi_select_pins_and_undo_preserve_originals() {
    let dir = std::env::temp_dir().join(format!("ripple-shelf-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut shelf = Shelf::default();
    let paths: Vec<_> = (0..4)
        .map(|n| {
            let p = dir.join(n.to_string());
            fs::write(&p, "unchanged").unwrap();
            p
        })
        .collect();
    shelf.add(paths.clone());
    shelf.change(Action::Tile(0));
    shelf.change(Action::Tile(2));
    assert_eq!(shelf.selected.len(), 2);
    shelf.change(Action::Preview);
    assert_eq!(shelf.preview, Some(2));
    shelf.change(Action::Pin);
    shelf.change(Action::Clear);
    assert_eq!(shelf.paths.len(), 2);
    shelf.change(Action::Undo);
    assert_eq!(shelf.paths.len(), 4);
    for p in paths {
        assert_eq!(fs::read_to_string(p).unwrap(), "unchanged");
    }
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn local_lyrics_support_multiple_stamps_and_ignore_invalid_lines() {
    let mut h = Hub {
        lyrics_on: true,
        lyrics: parse_lrc("[00:03.10][00:05]B\n[00:02.5]A\n[00:72]X"),
        ..Default::default()
    };
    assert!(h.lyric_frame(2.).is_none());
    assert_eq!(h.lyric_frame(2.5).unwrap().text, "A");
    assert_eq!(h.lyric_frame(3.1).unwrap().text, "B");
    assert_eq!(h.lyrics.len(), 3);
    h.sharing = true;
    assert!(h.lyric_frame(3.1).is_none());
    h.sharing = false;
    h.lyrics_on = false;
    assert!(h.lyric_frame(3.1).is_none());
    h.song = "Example".into();
    h.purge();
    assert!(h.lyrics.is_empty() && h.song.is_empty());
}
#[test]
fn alerts_preempt_live_status_without_stealing_a_panel() {
    let mut ui = Ui {
        allowed: true,
        live: Some(Panel::Focus),
        ..Default::default()
    };
    assert_eq!(ui.update(10., false).0, Mode::Live(Panel::Focus));
    ui.toast = Some(Panel::Transfers);
    assert_eq!(ui.update(11., false).0, Mode::Toast(Panel::Transfers));
    ui.panel = Some(Panel::Clipboard);
    assert_eq!(ui.update(12., false).0, Mode::Panel(Panel::Clipboard));
    ui.notice = Some(Notice::demo());
    assert_eq!(ui.update(13., false).0, Mode::Notice);
    ui.allowed = false;
    assert_eq!(ui.update(14., false).0, Mode::Hidden);
}
