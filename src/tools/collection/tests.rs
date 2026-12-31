use super::*;
use crate::tools::Action;

// Keep metadata independent of filesystem access, including a directory with
// a misleading extension and a file that has no cached size yet.
fn mixed() -> Shelf {
    let mut shelf = Shelf::default();
    for name in [
        "one.JPG",
        "paper.pdf",
        "two.png",
        "sheet.CSV",
        "three.svg",
        "four.webp",
        "bundle.tar.gz",
        "five.HEIC",
        "notes.md",
        "song.ogg",
        "film.mp4",
        "dir.jpg",
        "README",
    ] {
        let path = Path::new("/samples").join(name);
        if name != "README" {
            shelf
                .sizes
                .insert(path.clone(), (name != "dir.jpg").then_some(32));
        }
        shelf.paths.push(path);
    }
    shelf
}

#[test]
fn categories_use_the_same_kinds_as_the_tiles() {
    let mut s = mixed();
    assert_eq!(s.filter, Filter::All);
    assert_eq!(
        Filter::ALL.map(|filter| s.filter_count(filter)),
        [13, 5, 3, 1, 2, 1, 1]
    );
    for (filter, expected) in [
        (Filter::Image, vec![0, 2, 4, 5, 7]),
        (Filter::Document, vec![1, 3, 8]),
        (Filter::Archive, vec![6]),
        (Filter::Media, vec![9, 10]),
        (Filter::Folder, vec![11]),
        (Filter::Other, vec![12]),
    ] {
        s.set_filter(filter);
        assert_eq!(s.visible(), expected);
        assert_eq!(Filter::ALL[s.filter_cursor], filter);
    }
}

#[test]
fn filtered_pages_and_selection_use_absolute_slots() {
    let mut s = mixed();
    s.selected = vec![s.paths[3].clone(), s.paths[7].clone()];
    s.page = 2;
    s.filter_menu = true;
    s.preview = Some(3);
    s.preview_lines.push("old preview".into());
    s.set_filter(Filter::Image);
    assert!(!s.filter_menu && s.preview.is_none() && s.preview_lines.is_empty());
    assert_eq!(s.page, 0);
    assert_eq!(s.pages(), 2);
    assert_eq!(s.selected, [s.paths[7].clone()]);
    assert_eq!(s.file_index(1), Some(2));
    assert_eq!(s.file_index(PAGE), None);
    s.page = 1;
    assert_eq!(s.file_index(0), Some(7));
    assert_eq!(s.file_index(1), None);
    assert!(!s.all_visible_selected());
    s.toggle_all();
    assert!(s.all_visible_selected());
    assert_eq!(s.selected, [0, 2, 4, 5, 7].map(|i| s.paths[i].clone()));
    s.toggle_all();
    assert!(!s.all_visible_selected() && s.selected.is_empty());
    s.set_filter(Filter::Document);
    assert_eq!(s.page, 0);
    assert_eq!(s.file_index(1), Some(3));
}

#[test]
fn clearing_the_current_category_keeps_pins_and_the_previous_undo_on_noop() {
    let mut s = mixed();
    let original = s.paths.clone();
    s.pinned = vec![original[2].clone(), original[6].clone()];
    s.set_filter(Filter::Image);
    s.page = 1;
    s.selected = vec![original[2].clone(), original[7].clone()];
    assert!(s.clear_visible());
    assert_eq!(s.page, 0);
    assert_eq!(s.undo_slots, [0, 4, 5, 7]);
    assert_eq!(s.undo, [0, 4, 5, 7].map(|i| original[i].clone()));
    assert_eq!(
        s.paths,
        [1, 2, 3, 6, 8, 9, 10, 11, 12].map(|i| original[i].clone())
    );
    assert_eq!(s.visible(), [1]);
    assert_eq!(s.pinned, [original[2].clone(), original[6].clone()]);
    assert_eq!(s.selected, [original[2].clone()]);
    assert!(s.undo.iter().all(|path| !s.sizes.contains_key(path)));
    assert!(!s.remove_selected() && !s.clear_visible());
    assert_eq!(s.undo_slots, [0, 4, 5, 7]);
    assert_eq!(s.undo, [0, 4, 5, 7].map(|i| original[i].clone()));
    s.set_filter(Filter::Media);
    assert!(s.clear_visible());
    assert!(s.visible().is_empty() && !s.all_visible_selected());
    assert_eq!(s.pages(), 1);
    assert_eq!(s.file_index(0), None);
}

#[test]
fn batch_remove_and_undo_preserve_order_cached_sizes_and_pinned_references() {
    // Existing fixtures let the real undo path verify metadata without any
    // temporary files, including a folder, selected pins and unselected images.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let paths = [
        "src/sunset.jpg",
        "src/tools",
        "src/draw/demo/coast.svg",
        "src/draw/demo/files.svg",
        "Cargo.toml",
        "src/draw/demo/notes.svg",
    ]
    .map(|name| root.join(name));
    let mut s = Shelf::default();
    assert!(s.add(paths.to_vec()));
    let sizes = s.sizes.clone();
    s.set_filter(Filter::Image);
    s.pinned.push(paths[2].clone());
    s.selected = [5, 2, 0].map(|i| paths[i].clone()).to_vec();
    assert!(s.remove_selected());
    assert_eq!(s.undo_slots, [0, 5]);
    assert_eq!(s.undo, [paths[0].clone(), paths[5].clone()]);
    assert_eq!(s.paths, paths[1..5]);
    assert_eq!(s.selected, [paths[2].clone()]);
    s.change(Action::Undo);
    assert_eq!(s.paths, paths);
    assert_eq!(s.sizes, sizes);
    assert_eq!(s.pinned, [paths[2].clone()]);
    assert!(s.undo.is_empty() && s.undo_slots.is_empty());
}

#[test]
fn an_unavailable_reference_does_not_shift_later_items_during_partial_undo() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let paths =
        ["Cargo.lock", "Cargo.toml", "src/sunset.jpg", "src/tools.rs"].map(|name| root.join(name));
    let mut s = Shelf::default();
    assert!(s.add(paths.to_vec()));
    s.selected = vec![paths[0].clone(), paths[2].clone()];
    assert!(s.remove_selected());
    // Stand in for an offline file without moving anything on disk.
    s.undo[0] = root.join("Cargo.toml/unavailable");
    s.change(Action::Undo);
    assert_eq!(s.paths, paths[1..]);
    assert_eq!(s.undo_slots, [0]);
    s.undo[0] = paths[0].clone();
    s.change(Action::Undo);
    assert_eq!(s.paths, paths);
    assert!(s.undo.is_empty() && s.undo_slots.is_empty());
}
