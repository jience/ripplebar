use super::*;
use crate::model::{Hit, Layout, Mode, Pair, Shape, Side, Ui};

#[test]
fn filter_menu_and_batch_actions_share_targets_across_themes() {
    let mut t = Tools::default();
    let p = Panel::Files;
    t.shelf.paths = [
        "a.pdf",
        "a.png",
        "b.png",
        "c.jpg",
        "hidden.zip",
        "d.png",
        "e.png",
    ]
    .map(PathBuf::from)
    .to_vec();
    for theme in [Theme::Adaptive, Theme::Mist, Theme::Vinyl] {
        t.hub.style.theme = theme;
        let layout = t.file_layout();
        let y = layout.footer();
        t.shelf.change(Action::Filter(Filter::All));
        t.shelf.selected.clear();
        assert_eq!(t.hit(p, 112., y), Some(Action::FilterMenu));
        t.shelf.change(Action::FilterMenu);
        for i in 0..=Filter::ALL.len() {
            let (x, y, w, h) = Shelf::menu_rect(i);
            assert_eq!(
                t.hit(p, x + w / 2., y + h / 2.),
                Some(Shelf::menu_action(i))
            );
        }
        assert_eq!(t.hit(p, 256., 101.), None);
        t.shelf.change(Action::Filter(Filter::Image));
        t.shelf.change(Action::Next);
        let (x, top, w, h) = layout.bounds(0);
        assert_eq!(t.hit(p, x + w / 2., top + h / 2.), Some(Action::Tile(6)));
        let (x, top) = layout.remove_center(0);
        assert_eq!(t.hit(p, x, top), Some(Action::Remove(6)));
        assert_eq!(t.hit(p, 196., y), Some(Action::ToggleAll));
        t.shelf.change(Action::ToggleAll);
        assert_eq!(t.shelf.selected.len(), 5);
        assert_eq!(
            t.hit(p, layout.clear_center(&t.shelf), y),
            Some(Action::RemoveSelected)
        );
        t.shelf.change(Action::Filter(Filter::Folder));
        assert_eq!(t.hit(p, 256., 110.), Some(Action::Filter(Filter::All)));
        assert_eq!(t.hit(p, layout.clear_center(&t.shelf), y), None);
        assert!(t.shelf.selected.is_empty());
    }
}

#[test]
fn filtered_removal_undo_and_new_drops_preserve_original_files_and_slots() {
    let dir = std::env::temp_dir().join(format!("ripplebar-category-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let all = [
        "a.txt", "1.png", "b.md", "2.png", "c.pdf", "d.xlsx", "3.png", "e.txt", "pack.zip",
    ]
    .map(|name| dir.join(name));
    for file in &all {
        std::fs::write(file, "original").unwrap();
    }
    let mut s = Shelf::default();
    assert!(s.add(all[..8].to_vec()));
    s.pinned.push(all[2].clone());
    s.change(Action::Filter(Filter::Document));
    s.change(Action::Next);
    s.change(Action::ToggleAll);
    assert_eq!(s.total_bytes(), Some(40));
    s.change(Action::RemoveSelected);
    assert_eq!(s.paths, [1, 2, 3, 6].map(|i| all[i].clone()));
    assert_eq!(s.selected, s.pinned);
    assert_eq!(s.page, 0);
    s.change(Action::RemoveSelected);
    assert_eq!(s.undo.len(), 4);
    s.change(Action::Undo);
    assert_eq!(s.paths, all[..8]);
    assert_eq!(s.filter, Filter::Document);
    assert!(s.add(vec![all[8].clone()]));
    assert_eq!(s.filter, Filter::All);
    assert_eq!(s.file_index(0), Some(8));
    for path in all {
        assert_eq!(std::fs::read_to_string(path).unwrap(), "original");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn grid_list_and_legacy_layers_share_click_and_drag_targets() {
    let mut tools = Tools::default();
    tools.shelf.paths = (0..7)
        .map(|n| PathBuf::from(format!("/sample/{n}")))
        .collect();
    for theme in [Theme::Adaptive, Theme::Mist, Theme::Vinyl, Theme::Black] {
        tools.hub.style.theme = theme;
        let layout = tools.file_layout();
        for page in 0..2 {
            tools.shelf.page = page;
            for slot in 0..PAGE {
                let index = page * PAGE + slot;
                let (x, y, w, h) = layout.bounds(slot);
                let (rx, ry) = layout.remove_center(slot);
                let present = index < tools.shelf.paths.len();
                assert_eq!(
                    tools.hit(Panel::Files, x + w / 2., y + h / 2.),
                    present.then_some(Action::Tile(index))
                );
                assert_eq!(
                    tools.hit(Panel::Files, rx, ry),
                    present.then_some(Action::Remove(index))
                );
                if layout == FileLayout::Grid {
                    assert_eq!(
                        tools.hit(Panel::Files, x + w - 11.5, y + 12.),
                        present.then_some(Action::Tile(index))
                    );
                }
                if slot < PAGE - 1 {
                    let gap = if layout == FileLayout::List {
                        (x + w / 2., y + h + 1.)
                    } else {
                        (x + w + 1., y + h / 2.)
                    };
                    assert_eq!(tools.hit(Panel::Files, gap.0, gap.1), None);
                }
            }
            let y = layout.footer();
            assert_eq!(
                tools.hit(Panel::Files, layout.clear_center(&tools.shelf), y),
                Some(Action::Clear)
            );
            assert_eq!(
                tools.hit(Panel::Files, 335., y),
                (page == 1).then_some(Action::Prev)
            );
            assert_eq!(
                tools.hit(Panel::Files, 409., y),
                (page == 0).then_some(Action::Next)
            );
        }
        tools.shelf.preview = Some(4);
        assert_eq!(tools.hit(Panel::Files, 116., 91.), Some(Action::Button(9)));
        tools.shelf.preview = None;
    }
}

#[test]
fn pair_transforms_preserve_every_file_selection_and_exclude_the_side_card() {
    let mut tools = Tools::default();
    tools.shelf.paths = (0..PAGE).map(|n| format!("{n}.txt").into()).collect();
    let mode = Mode::Panel(Panel::Files);
    let mut ui = Ui {
        allowed: true,
        panel: Some(Panel::Files),
        ..Ui::default()
    };
    for companion in [Side::Focus, Side::Music] {
        let layout = Layout::Pair(Pair::Tools(Panel::Files, companion));
        let shape = Shape::presented(mode, layout);
        ui.motion.shape = shape;
        for slot in 0..PAGE {
            let (x, y, w, h) = tools.file_layout().bounds(slot);
            let px = x + w / 2. - 60.;
            let py = y + h / 2. + 8.;
            let (tx, ty) = shape.panel_coords(px, py).unwrap();
            let target = tools.hit(Panel::Files, tx, ty);
            assert_eq!(target, Some(Action::Tile(slot)));
            assert_eq!(
                ui.surface_hit(&tools, mode, 0., px, py),
                target.map(Hit::Tool)
            );
        }
        assert_eq!(shape.panel_coords(400., 70.), None);
        assert_eq!(shape.panel_coords(460., 70.), None);
    }
}

#[test]
fn cached_sizes_follow_multi_select_pins_and_undo_without_directory_walks() {
    let root = std::env::temp_dir().join(format!("ripplebar-shelf-layout-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let files: Vec<_> = (1..=5)
        .map(|n| {
            let path = root.join(format!("{n}.txt"));
            std::fs::write(&path, vec![b'x'; n]).unwrap();
            path
        })
        .collect();
    let mut tools = Tools::default();
    let s = &mut tools.shelf;
    s.add(files.clone());
    s.add(vec![root.clone()]);
    assert_eq!(s.sizes.get(&root), Some(&None));
    assert_eq!(s.total_bytes(), None);
    s.change(Action::Tile(0));
    s.change(Action::Tile(4));
    assert_eq!(s.total_bytes(), Some(6));
    s.change(Action::Pin);
    s.change(Action::Clear);
    assert_eq!(s.total_bytes(), Some(6));
    assert_eq!(s.paths, s.pinned);
    assert_eq!(s.sizes.len(), 2);
    s.change(Action::Undo);
    assert_eq!(s.sizes.len(), 6);
    assert_eq!(s.total_bytes(), Some(6));
    for (index, action) in [Action::Pin, Action::Preview, Action::CopyPath]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            tools.hit(Panel::Files, 125. + index as f64 * 87., 193.),
            Some(action)
        );
    }
    assert_eq!(tools.hit(Panel::Files, 385., 193.), None);
    tools.shelf.change(Action::Preview);
    assert_eq!(tools.shelf.preview_lines, ["xxxxx"]);
    tools.shelf.change(Action::Remove(0));
    assert_eq!(tools.hit(Panel::Files, 385., 193.), Some(Action::Undo));
    assert_eq!(tools.shelf.total_bytes(), Some(5));
    std::fs::remove_dir_all(root).unwrap();
    assert_eq!(tools.shelf.total_bytes(), Some(5));
}
