//! Native file-list drag and drop. Never advertise MOVE to either endpoint.
use crate::{
    app::{self, connect},
    model::Mode,
    native::*,
    tools::{Action, Panel, Tools},
};
use std::{
    ffi::{CStr, CString, OsStr},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

const COPY: u32 = 1;

fn uri_list(path: &Path) -> Option<Vec<u8>> {
    if !path.is_absolute() || !path.exists() {
        return None;
    }
    let path = CString::new(path.as_os_str().as_bytes()).ok()?;
    unsafe {
        let file = g_file_new_for_path(path.as_ptr());
        let raw = g_file_get_uri(file);
        let mut data = CStr::from_ptr(raw).to_bytes().to_vec();
        g_free(raw.cast());
        g_object_unref(file);
        data.extend_from_slice(b"\r\n");
        Some(data)
    }
}

unsafe fn local_paths(list: Ptr) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if list.is_null() {
        return paths;
    }
    unsafe {
        // GDK hands over the GSList nodes but retains the GFile objects.
        let head = gdk_file_list_get_files(list);
        let mut node = head;
        while !node.is_null() && paths.len() < 256 {
            let raw = g_file_get_path((*node).data);
            if !raw.is_null() {
                paths.push(PathBuf::from(OsStr::from_bytes(
                    CStr::from_ptr(raw).to_bytes(),
                )));
                g_free(raw.cast());
            }
            node = (*node).next;
        }
        g_slist_free(head);
    }
    paths
}

unsafe extern "C" fn drop_files(_: Ptr, value: Ptr, _: f64, _: f64, _: Ptr) -> i32 {
    let mut accepted = false;
    app::with(|a| {
        if !a.ui.allowed || a.ui.notice.is_some() || a.ui.indicator.is_some() {
            return;
        }
        let paths = unsafe { local_paths(g_value_get_boxed(value)) };
        a.tools.shelf.dragging = false;
        accepted = a.tools.shelf.add(paths);
        if accepted {
            a.tools.hub.style.added = app::now();
        }
        a.panel(Some(Panel::Files));
    });
    accepted as i32
}

#[test]
fn gdk_file_list_skips_remote_uris_and_keeps_local_paths() {
    unsafe extern "C" {
        fn gdk_file_list_new_from_array(files: *const Ptr, count: usize) -> Ptr;
        fn g_boxed_free(t: usize, p: Ptr);
    }
    unsafe {
        let files = [
            g_file_new_for_uri(c"file:///tmp/a%20b".as_ptr()),
            g_file_new_for_uri(c"https://example.invalid/image".as_ptr()),
            g_file_new_for_path(c"/tmp/设计.png".as_ptr()),
        ];
        let list = gdk_file_list_new_from_array(files.as_ptr(), files.len());
        for f in files {
            g_object_unref(f);
        }
        for _ in 0..2 {
            assert_eq!(
                local_paths(list),
                vec![PathBuf::from("/tmp/a b"), PathBuf::from("/tmp/设计.png")]
            );
        }
        g_boxed_free(gdk_file_list_get_type(), list);
    }
}
unsafe extern "C" fn enter(_: Ptr, _: f64, _: f64, _: Ptr) -> u32 {
    let mut result = 0;
    app::with(|a| {
        if a.ui.allowed && a.ui.notice.is_none() && a.ui.indicator.is_none() {
            a.tools.shelf.dragging = true;
            if a.ui.panel != Some(Panel::Files) || a.tools.hub.more_cursor.is_some() {
                a.panel(Some(Panel::Files));
            }
            a.wake();
            result = COPY;
        }
    });
    result
}
unsafe extern "C" fn leave(_: Ptr, _: Ptr) {
    app::with(|a| {
        a.tools.shelf.dragging = false;
        a.wake();
    });
}
fn drag_items(tools: &Tools, x: f64, y: f64) -> Option<(usize, &[PathBuf])> {
    let Action::Tile(i) = tools.hit(Panel::Files, x, y)? else {
        return None;
    };
    let shelf = &tools.shelf;
    let paths = if shelf.selected.contains(&shelf.paths[i]) {
        &shelf.selected[..]
    } else {
        &shelf.paths[i..=i]
    };
    Some((i, paths))
}

unsafe extern "C" fn prepare(source: Ptr, x: f64, y: f64, _: Ptr) -> Ptr {
    let mut provider = NIL;
    app::with(|a| {
        if !a.ui.allowed
            || a.mode != Mode::Panel(Panel::Files)
            || a.tools.hub.more_cursor.is_some()
            || a.ui.notice.is_some()
            || a.ui.indicator.is_some()
        {
            return;
        }
        let (x, y) = a.coords(x, y);
        let Some((x, y)) = a.ui.motion.shape.panel_coords(x, y) else {
            return;
        };
        let Some((i, paths)) = drag_items(&a.tools, x, y) else {
            return;
        };
        let Some(data) = paths
            .iter()
            .map(|p| uri_list(p))
            .collect::<Option<Vec<_>>>()
            .map(|v| v.concat())
        else {
            a.tools.shelf.feedback = crate::i18n::tr("文件已移动或不可用").into();
            a.wake();
            return;
        };
        unsafe {
            let bytes = g_bytes_new(data.as_ptr(), data.len());
            provider = gdk_content_provider_new_for_bytes(c"text/uri-list".as_ptr(), bytes);
            g_bytes_unref(bytes);
            let theme = gtk_icon_theme_get_for_display(gtk_widget_get_display(a.area));
            let shelf = &a.tools.shelf;
            let icon = if shelf.sizes.get(&shelf.paths[i]) == Some(&None) {
                c"folder"
            } else {
                c"text-x-generic"
            };
            let paintable = gtk_icon_theme_lookup_icon(theme, icon.as_ptr(), NIL, 40, 1, 0, 0);
            if !paintable.is_null() {
                gtk_drag_source_set_icon(source, paintable, 16, 16);
                g_object_unref(paintable);
            }
        }
    });
    provider
}
pub fn install(area: Ptr) {
    unsafe {
        let target = gtk_drop_target_new(gdk_file_list_get_type(), COPY);
        connect(target, c"drop", drop_files as *const (), NIL);
        connect(target, c"enter", enter as *const (), NIL);
        connect(target, c"leave", leave as *const (), NIL);
        gtk_widget_add_controller(area, target);
        let source = gtk_drag_source_new();
        gtk_drag_source_set_actions(source, COPY);
        connect(source, c"prepare", prepare as *const (), NIL);
        gtk_widget_add_controller(area, source);
    }
}

#[test]
fn drag_uses_visible_item_and_cross_page_selection_only() {
    use crate::hub::Theme;
    let mut tools = Tools::default();
    tools.shelf.paths = (0..6).map(|i| format!("/sample/{i}").into()).collect();
    tools.shelf.change(Action::Tile(0));
    tools.shelf.change(Action::Tile(4));
    tools.shelf.change(Action::Next);
    for theme in [Theme::Adaptive, Theme::Mist, Theme::Black] {
        tools.hub.style.theme = theme;
        let layout = tools.file_layout();
        let (x, y, w, h) = layout.bounds(0);
        let (cx, cy) = (x + w / 2., y + h / 2.);
        assert_eq!(
            drag_items(&tools, cx, cy),
            Some((4, tools.shelf.selected.as_slice()))
        );
        let (x, y, w, h) = layout.bounds(1);
        assert_eq!(
            drag_items(&tools, x + w / 2., y + h / 2.),
            Some((5, &tools.shelf.paths[5..]))
        );
        let (rx, ry) = layout.remove_center(0);
        assert!(drag_items(&tools, rx, ry).is_none());
        tools.shelf.preview = Some(4);
        assert!(drag_items(&tools, cx, cy).is_none());
        tools.shelf.preview = None;
        tools.hub.toggle_more(Panel::Files);
        assert!(drag_items(&tools, cx, cy).is_none());
        tools.hub.toggle_more(Panel::Files);
    }
}

#[test]
fn local_uri_is_escaped_once_and_only_when_available() {
    let dir = std::env::temp_dir().join(format!("island #中文-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let uri = String::from_utf8(uri_list(&dir).unwrap()).unwrap();
    assert!(uri.starts_with("file:///") && uri.contains("%20%23") && uri.ends_with("\r\n"));
    std::fs::remove_dir(dir.clone()).unwrap();
    assert!(uri_list(&dir).is_none());
}
