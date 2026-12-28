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
    for (i, &p) in TABS.iter().enumerate() {
        let x = 91.5 + 27. * i as f64;
        assert_eq!(tools.hit(Panel::Files, x, 20.), Some(Action::Select(p)));
        assert_eq!(Panel::parse(p.key()), Some(p));
    }
    tools.hub.tabs = vec![Panel::Agenda, Panel::Usage];
    assert_eq!(tools.hub.default_panel(), Panel::Agenda);
    assert_eq!(tools.hub.next(Panel::Agenda, -1), Panel::Usage);
    assert_eq!(tools.hub.next(Panel::Usage, 1), Panel::Agenda);
    tools.hub.home = "last".into();
    tools.hub.last = Panel::Usage;
    assert_eq!(tools.hub.default_panel(), Panel::Usage);
    assert_eq!(tools.hit(Panel::Usage, 372., 21.), Some(Action::Settings));
}
#[test]
fn switching_and_animation_never_exceed_the_wayland_surface() {
    use crate::model::{CX, HEIGHT};
    for speed in [0.5, 1., 2.] {
        let mut ui = Ui {
            allowed: true,
            ..Ui::default()
        };
        ui.motion.speed = speed;
        for (idx, tab) in TABS.into_iter().enumerate() {
            ui.panel = Some(tab);
            for f in 0..65 {
                ui.update(idx as f64 * 1.3 + f as f64 / 60., true);
                let s = ui.motion.shape;
                assert!(s.h * 1.2 <= HEIGHT as f64);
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
    let mut h = Hub::default();
    h.record("Example", "example", 20);
    assert!(h.inbox.entries.is_empty());
    h.history_enabled = true;
    h.record("Example", "example", 21);
    h.record("Example", "example", 23);
    assert_eq!(h.inbox.entries.len(), 1);
    assert_eq!(h.inbox.entries[0].count, 1);
    h.record("Example", "another", 25);
    assert_eq!(h.inbox.entries[0].count, 2);
    assert_eq!(h.inbox.entries.len(), 1);
    h.purge();
    h.privacy = true;
    h.record("Example", "private", 33);
    assert_ne!(h.inbox.entries[0].sub, "private");
    h.sharing = true;
    h.record("Second", "example", 34);
    assert_eq!(h.inbox.entries.len(), 1);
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
    let h = Hub {
        lyrics: parse_lrc("[00:03.10][00:05]B\n[00:02.5]A\n[00:72]X"),
        ..Default::default()
    };
    assert_eq!(h.lyric(2.), None);
    assert_eq!(h.lyric(2.5), Some("A"));
    assert_eq!(h.lyric(3.1), Some("B"));
    assert_eq!(h.lyrics.len(), 3);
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
