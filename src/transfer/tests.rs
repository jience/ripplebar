use super::*;
use crate::tools::Filter;

#[test]
fn filtered_drag_matches_the_visible_paths_and_cannot_cross_menu() {
    let mut tools = Tools::default();
    tools.shelf.paths = ["readme.md", "one.png", "two.pdf", "three.png"]
        .map(PathBuf::from)
        .to_vec();
    tools.shelf.change(Action::Tile(0));
    tools.shelf.set_filter(Filter::Image);
    tools.shelf.toggle_all();
    let (x, y, w, h) = tools.file_layout().bounds(1);
    let (cx, cy) = (x + w / 2., y + h / 2.);
    let (index, paths) = drag_items(&tools, cx, cy).unwrap();
    assert_eq!(index, 3);
    assert_eq!(
        paths,
        &[PathBuf::from("one.png"), PathBuf::from("three.png")]
    );
    tools.shelf.filter_menu = true;
    assert!(drag_items(&tools, cx, cy).is_none());
    tools.shelf.filter_menu = false;
    tools.shelf.selected.push("readme.md".into());
    assert!(drag_items(&tools, cx, cy).is_none());
}

#[test]
fn portal_file_transfers_are_not_redeemed_on_hover() {
    unsafe extern "C" {
        fn gdk_content_formats_new(mimes: *const Str, count: u32) -> Ptr;
        fn gdk_content_formats_unref(formats: Ptr);
    }
    for (mime, second, eligible) in [
        (c"text/uri-list", c"text/plain", true),
        (c"text/plain", c"image/png", false),
        (
            c"text/uri-list",
            c"application/vnd.portal.filetransfer",
            false,
        ),
        (c"application/vnd.portal.files", c"text/uri-list", false),
    ] {
        let names = [mime.as_ptr(), second.as_ptr()];
        unsafe {
            let formats = gdk_content_formats_new(names.as_ptr(), 2);
            assert_eq!(plain_offer(formats), eligible);
            gdk_content_formats_unref(formats);
        }
    }
}

#[test]
fn native_and_deserialized_file_offers_keep_the_gtk_copy_contract() {
    unsafe extern "C" {
        fn gdk_content_formats_new(mimes: *const Str, count: u32) -> Ptr;
        fn gdk_content_formats_new_for_gtype(kind: usize) -> Ptr;
        fn gdk_content_formats_union_deserialize_gtypes(formats: Ptr) -> Ptr;
        fn gdk_content_formats_unref(formats: Ptr);
    }
    unsafe {
        let target = gtk_drop_target_new(gdk_file_list_get_type(), COPY);
        let native = gdk_content_formats_new_for_gtype(gdk_file_list_get_type());
        assert!(compatible(target, native, COPY));
        assert!(!compatible(target, native, 2)); // MOVE only
        gdk_content_formats_unref(native);
        for (mimes, expect, preload) in [
            ([c"text/uri-list", c"text/plain"], true, true),
            (
                [c"text/uri-list", c"application/vnd.portal.filetransfer"],
                true,
                false,
            ),
            ([c"text/plain", c"image/png"], false, false),
        ] {
            let names = mimes.map(|mime| mime.as_ptr());
            let offered = gdk_content_formats_new(names.as_ptr(), 2);
            // This is the same conversion GdkDrop performs for Wayland offers.
            let formats = gdk_content_formats_union_deserialize_gtypes(offered);
            assert_eq!(compatible(target, formats, COPY | 2), expect);
            assert_eq!(plain_offer(formats), preload);
            gdk_content_formats_unref(formats);
        }
        g_object_unref(target);
    }
}

#[test]
fn source_releases_icons_on_drag_end_and_privacy_change() {
    let mut tools = Tools::default();
    tools.shelf.paths.push("private.png".into());
    unsafe {
        let source = gtk_drag_source_new();
        gtk_drag_source_set_actions(source, COPY);
        preview::set_icon(source, &tools, 0, 12);
        ACTIVE.set(source);
        NEXT.set(Some((0, 12)));
        hide_preview();
        assert!(ACTIVE.get().is_null());
        assert!(NEXT.get().is_none());
        preview::set_icon(source, &tools, 0, 1);
        ACTIVE.set(source);
        drag_end(source, NIL, 0, NIL);
        assert!(ACTIVE.get().is_null());
        g_object_unref(source);
    }
}
